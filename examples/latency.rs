//! Times of 200 requests, where some were not in the cache. The average is a time that almost none had.

fn main() -> Result<(), diptest::Error> {
    // About one in four is slower. The numbers are always the same ones.
    let mut state = 1_u32;
    let mut random = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(state >> 8) / f64::from(1 << 24)
    };
    let times: Vec<f64> = (0..200)
        .map(|_| {
            let noise = random() + random() + random() - 1.5;
            let is_slow = random() < 0.25;
            if is_slow {
                1.8 + noise * 0.3
            } else {
                1.0 + noise * 0.2
            }
        })
        .collect();

    let average = times.iter().sum::<f64>() / 200.0;
    let near = times
        .iter()
        .filter(|time| (*time - average).abs() < 0.05)
        .count();
    println!("average: {average:.2} ms, and {near} of 200 are closer than 0.05 ms to it");

    let test = diptest::diptest(&times)?;
    println!("{test}");
    if test.p_value < 0.05 {
        println!(
            "more than one peak; the main one: {:.2} to {:.2} ms",
            test.peak.start(),
            test.peak.end()
        );
    }
    Ok(())
}
