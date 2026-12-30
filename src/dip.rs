//! The dip, from its definition.
//!
//! A distribution has one peak if it is convex before a point and concave after it. The dip is the least
//! distance between the distribution of the data and one like that.
//!
//! At each value the distribution of the data jumps, from the count of what is below to that plus its own. A
//! distance `d` is enough for an interval of the peak if, before it, the greatest convex curve below the lower
//! ends of the jumps is not more than `2 d` below the upper ends, after it the same with the least concave curve
//! above the upper ends, and inside it both curves are not farther than `2 d` from each other. This starts with
//! everything as the peak and makes it smaller while what is inside asks for more than what is outside.

// The counts are exact up to 2^53, which does not fit in memory.
#![allow(clippy::cast_precision_loss)]

/// Above this, a value multiplied by a count could be infinite.
const LARGE: f64 = 1e290;
/// It is exact, because it is a power of two.
const LESS: f64 = 1.0 / (1_u128 << 64) as f64;

/// Different values in order, and how many there are up to each one. The first count is 0.
pub struct Steps<'a> {
    sorted: &'a [f64],
    values: Vec<f64>,
    counts: Vec<usize>,
}

/// One end of the jump at a value.
type Height<'a> = fn(&Steps<'a>, usize) -> f64;

/// The dip, and the first and the last value of the peak.
pub struct Found {
    pub dip: f64,
    pub peak: [f64; 2],
}

impl<'a> Steps<'a> {
    /// The data must be in order, without `NaN` or infinities, and not empty.
    pub fn new(sorted: &'a [f64]) -> Self {
        let mut values = Vec::with_capacity(sorted.len());
        let mut counts = Vec::with_capacity(sorted.len() + 1);
        counts.push(0);
        let is_large = sorted.iter().any(|value| value.abs() > LARGE);
        let scale = if is_large { LESS } else { 1.0 };
        for (index, value) in sorted.iter().enumerate() {
            let value = value * scale;
            if values.last() == Some(&value) {
                counts.pop();
            } else {
                values.push(value);
            }
            counts.push(index + 1);
        }
        Self {
            sorted,
            values,
            counts,
        }
    }

    pub fn find(&self) -> Found {
        let (before, after) = (self.convex(), self.concave());
        let (mut left, mut right) = (0, self.values.len() - 1);
        // Twice the dip, in data.
        let mut twice = 0.0_f64;
        while left < right {
            // The corners of both curves between `left` and `right`, which are corners in any smaller interval.
            let mut low = vec![right];
            while let Some(&corner) = low.last().filter(|&&corner| corner > left) {
                low.push(before[corner]);
            }
            low.reverse();
            let mut high = vec![left];
            while let Some(&corner) = high.last().filter(|&&corner| corner < right) {
                high.push(after[corner]);
            }

            let (most, start, end) = self.widest(&low, &high);
            if most <= twice {
                break;
            }
            for index in left..start {
                twice = twice.max(self.upper(index) - self.on(&low, index, Self::lower));
            }
            for index in end + 1..=right {
                twice = twice.max(self.on(&high, index, Self::upper) - self.lower(index));
            }
            (left, right) = (start, end);
        }
        let count = self.sorted.len() as f64;
        Found {
            dip: twice / (2.0 * count),
            // Values that became equal when they were multiplied are in the same step.
            peak: [
                self.sorted[self.counts[left]],
                self.sorted[self.counts[right + 1] - 1],
            ],
        }
    }

    /// Where the two curves are farthest from each other, and the corners around it.
    fn widest(&self, low: &[usize], high: &[usize]) -> (f64, usize, usize) {
        let mut widest = (-1.0, 0, 0);
        for &index in low {
            let gap = self.on(high, index, Self::upper) - self.lower(index);
            if gap > widest.0 {
                widest = (
                    gap,
                    index,
                    high[high.partition_point(|&corner| corner < index)],
                );
            }
        }
        for &index in high {
            let gap = self.upper(index) - self.on(low, index, Self::lower);
            if gap > widest.0 {
                widest = (
                    gap,
                    low[low.partition_point(|&corner| corner <= index) - 1],
                    index,
                );
            }
        }
        widest
    }

    /// The height of a curve at a value.
    fn on(&self, corners: &[usize], index: usize, height: Height<'a>) -> f64 {
        let next = corners.partition_point(|&corner| corner < index);
        let end = corners[next];
        if end == index {
            return height(self, index);
        }
        let start = corners[next - 1];
        let part =
            (self.values[index] - self.values[start]) / (self.values[end] - self.values[start]);
        height(self, start) + (height(self, end) - height(self, start)) * part
    }

    fn lower(&self, index: usize) -> f64 {
        self.counts[index] as f64
    }

    fn upper(&self, index: usize) -> f64 {
        self.counts[index + 1] as f64
    }

    /// For each value, the corner before it in the greatest convex curve that ends there.
    fn convex(&self) -> Vec<usize> {
        let mut before = vec![0; self.values.len()];
        for index in 1..self.values.len() {
            let mut corner = index - 1;
            while corner > 0 && self.bend([before[corner], corner, index], Self::lower) <= 0.0 {
                corner = before[corner];
            }
            before[index] = corner;
        }
        before
    }

    /// For each value, the corner after it in the least concave curve that starts there.
    fn concave(&self) -> Vec<usize> {
        let last = self.values.len() - 1;
        let mut after = vec![last; self.values.len()];
        for index in (0..last).rev() {
            let mut corner = index + 1;
            while corner < last && self.bend([index, corner, after[corner]], Self::upper) >= 0.0 {
                corner = after[corner];
            }
            after[index] = corner;
        }
        after
    }

    /// If the slope from `start` to `middle` is less than the one from there to `end`, or more, or the same.
    ///
    /// It multiplies instead of dividing, and then values that are almost the same do not overflow.
    fn bend(&self, corners: [usize; 3], height: Height<'a>) -> f64 {
        let [start, middle, end] = corners;
        let first =
            (height(self, middle) - height(self, start)) * (self.values[end] - self.values[middle]);
        let second =
            (height(self, end) - height(self, middle)) * (self.values[middle] - self.values[start]);
        second - first
    }
}
