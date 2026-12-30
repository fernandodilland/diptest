//! Hartigan's dip test: do these numbers have one peak, or more?
//!
//! Times with and without cache, or from two kinds of processor cores, have two peaks. The average falls
//! between them, where there is almost nothing, and nothing warns about it. This does, without assuming any
//! shape.
//!
//! ```
//! # fn main() -> Result<(), diptest::Error> {
//! let times = [
//!     1.02, 1.93, 0.98, 1.01, 1.95, 1.04, 1.89, 0.97, 1.00, 1.92, //
//!     1.03, 0.99, 1.91, 1.01, 1.94, 1.05, 0.96, 1.90, 1.02, 1.88,
//! ];
//! let test = diptest::diptest(&times)?;
//! if test.p_value < 0.05 {
//!     println!("more than one peak; the main one is {:?}", test.peak);
//! }
//! # assert!(test.p_value < 0.05 && test.peak.contains(&1.0) && !test.peak.contains(&1.9));
//! # Ok(())
//! # }
//! ```
//!
//! This is an independent implementation, written from the definition of the test. It is not related to the
//! packages with the same name for [R](https://github.com/mmaechler/diptest) and
//! [Python](https://github.com/RUrlus/diptest).
//!
//! # What it does not say
//!
//! It does not count the peaks, and does not say where to split the data. Two peaks that are close, or a
//! very small one, look like one. If it finds nothing, that does not prove that there is only one.
//!
//! A narrow group at the edge of a wide and flat one is a single peak, but it warns too often: with a tenth of
//! 300 values in the group, 26 % of the lists have a probability of less than 0.05.
//!
//! The values must be independent. If each one is like the one before, for example because the machine was
//! slower for a while, it warns too often.
//!
//! Rounded data also looks like many peaks, one in each value. Before using it, add to each value a number at
//! random between minus half a step and half a step.
mod dip;
mod table;

use std::{error, fmt, ops::RangeInclusive};

/// The result of [`diptest`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Dip {
    /// How far the data is from having only one peak: the least distance between its distribution and any one
    /// with a single peak. It is 0.25 at most.
    pub dip: f64,
    /// How often as many values from a uniform distribution, which has only one peak, would have this dip or
    /// more by chance. If it is less than 0.05, there is probably more than one peak.
    ///
    /// With a normal or an exponential distribution, it is less often. But not with all: see [the narrow group
    /// at the edge](crate#what-it-does-not-say). It is never less than 0.0001, which means "that or less".
    pub p_value: f64,
    /// Where the main peak is: from the first to the last value of it.
    ///
    /// Of the distributions with one peak that are the closest to the data, at least one has it here.
    pub peak: RangeInclusive<f64>,
    /// How many values there were.
    pub count: usize,
}

impl fmt::Display for Dip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let least = if self.p_value > table::LEAST {
            "="
        } else {
            "<="
        };
        write!(
            f,
            "dip = {:.4}, p {least} {:.4}, n = {}",
            self.dip, self.p_value, self.count
        )
    }
}

/// Why there is no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// There is no data.
    Empty,
    /// The value at this position is `NaN` or infinite.
    NotFinite(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("there is no data"),
            Self::NotFinite(index) => {
                write!(f, "the value at position {index} is not a finite number")
            }
        }
    }
}

impl error::Error for Error {}

/// Tells if the data has one peak, or more. The order does not matter.
///
/// With fewer than four values it cannot tell, and `p_value` is 1.
///
/// # Errors
///
/// If there is no data, or if a value is `NaN` or infinite.
pub fn diptest(data: &[f64]) -> Result<Dip, Error> {
    if data.is_empty() {
        return Err(Error::Empty);
    }
    if let Some(index) = data.iter().position(|value| !value.is_finite()) {
        return Err(Error::NotFinite(index));
    }
    let mut sorted = data.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);
    let found = dip::Steps::new(&sorted).find();
    Ok(Dip {
        dip: found.dip,
        p_value: table::p_value(found.dip, data.len()),
        peak: found.peak[0]..=found.peak[1],
        count: data.len(),
    })
}
