//! Randomness from the operating system.

/// Returns `N` random bytes.
pub fn bytes<const N: usize>() -> Result<[u8; N], getrandom::Error> {
    let mut out = [0; N];
    getrandom::fill(&mut out)?;
    Ok(out)
}

/// Returns a random number from `min` to `max`, both included.
pub fn in_range(min: u32, max: u32) -> Result<u32, getrandom::Error> {
    let (low, high) = (min.min(max), min.max(max));
    let span = u64::from(high - low) + 1;
    // Values at the top that do not fill a whole span would favour small
    // results, so they are drawn again.
    let limit = (1u64 << 32) - ((1u64 << 32) % span);
    loop {
        let value = u64::from(getrandom::u32()?);
        if value < limit {
            // Below `span`, so the sum stays at most `high`.
            return Ok(low + (value % span) as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_in_the_range() {
        for _ in 0..1000 {
            let value = in_range(5, 9).unwrap();
            assert!((5..=9).contains(&value));
        }
    }

    #[test]
    fn a_range_of_one_number_gives_that_number() {
        assert_eq!(in_range(7, 7).unwrap(), 7);
    }
}
