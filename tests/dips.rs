//! The dip against its definition, solved apart, and the probability against new simulations.

use diptest::{Dip, Error, diptest};
use proptest::prelude::*;

fn test(data: &[f64]) -> Dip {
    diptest(data).unwrap()
}

/// Each line was solved with `linprog` of scipy: the least distance, and then the data.
#[test]
fn like_scipy() {
    let mut count = 0;
    for line in include_str!("data/dips.txt").lines().skip(2) {
        let numbers: Vec<f64> = line
            .split(' ')
            .map(|number| number.parse().unwrap())
            .collect();
        let found = test(&numbers[1..]);
        assert!((found.dip - numbers[0]).abs() < 1e-8, "{found:?} {line}");
        count += 1;
    }
    assert_eq!(count, 600);
}

/// `SplitMix64`.
struct Random(u64);

impl Random {
    #[allow(clippy::cast_precision_loss)]
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    }
}

/// How many of 10,000 lists have a probability of less than 0.05.
fn alarms(count: usize, value: impl FnMut(&mut Random) -> f64) -> usize {
    less_than(0.05, count, value)
}

fn less_than(limit: f64, count: usize, mut value: impl FnMut(&mut Random) -> f64) -> usize {
    let mut random = Random(count as u64);
    let lists = (0..10_000).map(|_| (0..count).map(|_| value(&mut random)).collect::<Vec<_>>());
    lists.filter(|list| test(list).p_value < limit).count()
}

/// Sizes that are in the table, and others that are between two or after the last one.
#[test]
fn one_of_twenty_uniform_lists() {
    for count in [4, 7, 11, 17, 60, 100, 400] {
        let alarms = alarms(count, Random::next);
        assert!((410..590).contains(&alarms), "{count}: {alarms}");
    }
}

/// These are between two probabilities of the table.
#[test]
fn other_probabilities() {
    for (limit, range) in [(0.25, 2_350..2_650), (0.06, 520..680)] {
        let found = less_than(limit, 50, Random::next);
        assert!(range.contains(&found), "{limit}: {found}");
    }
}

#[test]
fn one_peak_and_two() {
    let bell = |random: &mut Random| (0..6).map(|_| random.next()).sum::<f64>();
    assert!(alarms(50, bell) < 100);
    let two = |random: &mut Random| bell(random) + if random.next() < 0.4 { 4.0 } else { 0.0 };
    // The Python package sees 82 % of 4,000 lists like these.
    let seen = alarms(50, two);
    assert!((8_000..8_450).contains(&seen), "{seen}");
}

#[test]
fn few_or_equal() {
    let one = test(&[5.0]);
    assert_eq!(
        (one.dip, one.p_value, one.peak, one.count),
        (0.0, 1.0, 5.0..=5.0, 1)
    );
    let equal = test(&[-2.5; 1_000]);
    assert_eq!(
        (equal.dip, equal.p_value, equal.peak),
        (0.0, 1.0, -2.5..=-2.5)
    );
    assert_eq!(test(&[0.0, -0.0]).dip, 0.0);
    assert_eq!(
        (test(&[1.0, 2.0]).dip, test(&[1.0, 2.0]).p_value),
        (0.25, 1.0)
    );
    assert_eq!(test(&[1.0, 5.0, 6.0]).p_value, 1.0);
    // At the same distance from each other, it is the least that there can be.
    let line: Vec<f64> = (0..100).map(f64::from).collect();
    assert!((test(&line).dip - 0.005).abs() < 1e-12);
    assert_eq!(test(&line).p_value, 1.0);
}

#[test]
fn two_groups() {
    let mut data = vec![1.0; 60];
    data.extend([9.0; 40]);
    let test = test(&data);
    // The group of 40 is a jump of 0.4, and the closest curve goes through the middle of it.
    assert_eq!(
        (test.dip, test.p_value, test.peak),
        (0.2, 0.0001, 1.0..=1.0)
    );
    assert_eq!(test.count, 100);
}

#[test]
fn text() {
    assert_eq!(
        test(&[1.0, 2.0]).to_string(),
        "dip = 0.2500, p = 1.0000, n = 2"
    );
    let mut data = vec![1.0; 60];
    data.extend([9.0; 40]);
    assert_eq!(
        test(&data).to_string(),
        "dip = 0.2000, p <= 0.0001, n = 100"
    );
    assert_eq!(
        Error::NotFinite(3).to_string(),
        "the value at position 3 is not a finite number"
    );
    assert_eq!(Error::Empty.to_string(), "there is no data");
}

#[test]
fn errors() {
    assert_eq!(diptest(&[]), Err(Error::Empty));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(diptest(&[1.0, 2.0, bad, bad]), Err(Error::NotFinite(2)));
    }
}

/// The same shape with very large and very small numbers.
#[test]
fn any_scale() {
    let shape = [0.0, 1.0, 2.0, 5.0, 11.0, 12.0, 13.0, 15.0, 16.0];
    let expected = test(&shape);
    for scale in [f64::from_bits(1), 1e-300, 1e-9, 1e9, 1e300, f64::MAX / 16.0] {
        let found = test(&shape.map(|value| value * scale));
        assert!(
            (found.dip - expected.dip).abs() < 1e-12,
            "{scale} {found:?}"
        );
        assert_eq!(*found.peak.start(), expected.peak.start() * scale);
        assert_eq!(*found.peak.end(), expected.peak.end() * scale);
    }
    let far = test(&[f64::MIN, f64::MIN, -1.0, 0.0, 1.0, f64::MAX, f64::MAX]);
    assert!(far.dip > 1.0 / 7.0 - 1e-12 && far.dip < 0.25, "{far:?}");
}

/// The peak is made of values of the list, also when there are very large ones that make the others too small
/// to be multiplied exactly.
#[test]
fn peak_next_to_a_huge_value() {
    let peak = test(&[1.7e308, 1e-300, 2e-300, 3e-300, 4e-300, 5e-300]).peak;
    assert_eq!(peak, 3e-300..=5e-300);
}

fn data() -> impl Strategy<Value = Vec<f64>> {
    let few = prop::collection::vec((-9_i8..9).prop_map(f64::from), 1..60);
    prop_oneof![few, prop::collection::vec(-1e6..1e6, 1..60)]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn always(data in data(), scale in 1..40) {
        let found = test(&data);
        prop_assert!((0.0..=0.25).contains(&found.dip) && (0.0001..=1.0).contains(&found.p_value));
        prop_assert!(data.contains(found.peak.start()) && data.contains(found.peak.end()));
        prop_assert!(found.peak.start() <= found.peak.end());
        if data.iter().any(|value| value.total_cmp(&data[0]).is_ne()) {
            prop_assert!(found.dip >= 0.5 / data.len() as f64 - 1e-12);
        }

        // Backwards, the other way around, and with another unit.
        let mut other: Vec<f64> = data.iter().map(|value| value * -f64::from(scale)).collect();
        other.reverse();
        prop_assert!((test(&other).dip - found.dip).abs() < 1e-12);

        // As large as they can be. The distances between them are infinite.
        let most = data.iter().fold(1.0, |most: f64, value| most.max(value.abs()));
        let huge: Vec<f64> = data.iter().map(|value| value / most * f64::MAX).collect();
        prop_assert!((test(&huge).dip - found.dip).abs() < 1e-9);
    }

    /// Any bits at all.
    #[test]
    fn no_panic(bits in prop::collection::vec(any::<u64>(), 0..40)) {
        let data: Vec<f64> = bits.into_iter().map(f64::from_bits).collect();
        if let Ok(found) = diptest(&data) {
            prop_assert!((0.0..=0.25).contains(&found.dip), "{:?}", found);
            prop_assert!(data.contains(found.peak.start()) && data.contains(found.peak.end()));
        }
    }
}
