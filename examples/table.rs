//! Makes `src/table.rs` again, by simulating uniform data: `cargo run --release --example table -- 2000000`.

use std::{env, thread};

const SIZES: [usize; 24] = [
    4, 5, 6, 7, 8, 9, 10, 12, 15, 20, 25, 30, 40, 50, 70, 100, 150, 200, 300, 500, 1_000, 2_000,
    5_000, 40_000,
];
const CHANCES: [f64; 23] = [
    0.99, 0.95, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.15, 0.1, 0.07, 0.05, 0.03, 0.02, 0.01,
    0.005, 0.002, 0.001, 0.0005, 0.0002, 0.0001,
];

/// `SplitMix64`, by Steele, Lea and Flood (2014).
struct Random(u64);

impl Random {
    /// More than 0, and 1 at most.
    #[allow(clippy::cast_precision_loss)]
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (((mixed ^ (mixed >> 31)) >> 11) + 1) as f64 / (1_u64 << 53) as f64
    }
}

/// The dip of uniform data. Sorted, the steps between uniform values are like exponential ones.
fn simulate(random: &mut Random, data: &mut [f64]) -> f64 {
    let mut sum = 0.0;
    for value in &mut *data {
        sum -= random.next().ln();
        *value = sum;
    }
    diptest::diptest(data).map_or(0.0, |test| test.dip)
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn main() {
    let most = env::args()
        .nth(1)
        .and_then(|times| times.parse().ok())
        .unwrap_or(10_000_usize);
    println!(
        "const TABLE: [(usize, [f64; {}]); {}] = [",
        CHANCES.len(),
        SIZES.len()
    );
    for size in SIZES {
        // The large ones take longer.
        let times = if size <= 500 {
            most / 2
        } else if size <= 5_000 {
            most / 4
        } else {
            most / 20
        };
        let parts = [1, 2].map(|part| {
            thread::spawn(move || {
                let mut random = Random(((size as u64) << 32) | (part << 62));
                let mut data = vec![0.0; size];
                (0..times)
                    .map(|_| simulate(&mut random, &mut data))
                    .collect::<Vec<_>>()
            })
        });
        let mut dips: Vec<f64> = parts
            .into_iter()
            .flat_map(|part| part.join().unwrap_or_default())
            .collect();
        dips.sort_unstable_by(|first, second| second.total_cmp(first));
        let root = (size as f64).sqrt();
        let row = CHANCES
            .map(|chance| format!("{:.4}", root * dips[(chance * dips.len() as f64) as usize]));
        println!("    ({size}, [{}]),", row.join(", "));
    }
    println!("];");
}
