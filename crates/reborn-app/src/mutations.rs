pub fn exercise(seed: &[u8], check: impl Fn(&[u8])) {
    // Reproducible mutations of synthetic input. Increase depth locally.
    let runs = std::env::var("REBORN_FUZZ_RUNS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(4096);
    let mut state = 1234567u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state as usize
    };
    for _ in 0..runs {
        let mut input = seed.to_vec();
        for _ in 0..=(next() >> 16) % 12 {
            let i = next() % input.len().max(1);
            match next() % 5 {
                0 => input.truncate(i),
                1 => input.insert(i, next() as u8),
                2 => input.extend_from_within(i..),
                _ if !input.is_empty() => input[i] = next() as u8,
                _ => {}
            }
        }
        check(&input);
    }
}
