/// First steps of the ladder, repeated at every power of ten: 10, 25, 50, 100, 250, 500, 1000…
const STEPS: [u64; 3] = [10, 25, 50];

/// Highest milestone at or below `total`.
pub fn highest_reached(total: u64) -> Option<u64> {
    ladder().take_while(|step| *step <= total).last()
}

fn ladder() -> impl Iterator<Item = u64> {
    std::iter::successors(Some(1_u64), |scale| scale.checked_mul(10))
        .flat_map(|scale| STEPS.map(|step| step.checked_mul(scale)))
        .map_while(|step| step)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn climbs_by_10_25_50() {
        let steps: Vec<u64> = ladder().take(8).collect();
        assert_eq!(steps, [10, 25, 50, 100, 250, 500, 1_000, 2_500]);
    }

    #[test]
    fn finds_the_highest_step() {
        let cases = [
            (0, None),
            (9, None),
            (10, Some(10)),
            (24, Some(10)),
            (99, Some(50)),
            (2_499, Some(1_000)),
            (1_000_000, Some(1_000_000)),
        ];
        for (total, expected) in cases {
            assert_eq!(highest_reached(total), expected, "total {total}");
        }
        assert!(highest_reached(u64::MAX).is_some());
    }
}
