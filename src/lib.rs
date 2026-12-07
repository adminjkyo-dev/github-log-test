/// The total size and whether it strictly exceeds the supplied limit.
#[derive(Debug, PartialEq, Eq)]
pub struct SizeSummary {
    pub total_bytes: u64,
    pub exceeds_limit: bool,
}

/// The sum of the input sizes cannot be represented as a `u64`.
#[derive(Debug, PartialEq, Eq)]
pub struct SizeOverflow;

/// Sums file sizes in bytes and compares the result with the limit.
///
/// Returns `SizeOverflow` if the sum cannot be represented as a `u64`.
pub fn summarize_sizes(sizes: &[u64], limit: u64) -> Result<SizeSummary, SizeOverflow> {
    let total_bytes = sizes
        .iter()
        .try_fold(0u64, |total, &size| total.checked_add(size).ok_or(SizeOverflow))?;

    Ok(SizeSummary {
        total_bytes,
        exceeds_limit: total_bytes > limit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_list_with_zero_limit() {
        assert_eq!(
            summarize_sizes(&[], 0),
            Ok(SizeSummary {
                total_bytes: 0,
                exceeds_limit: false,
            })
        );
    }

    #[test]
    fn exact_limit() {
        assert_eq!(
            summarize_sizes(&[2, 3], 5),
            Ok(SizeSummary {
                total_bytes: 5,
                exceeds_limit: false,
            })
        );
    }

    #[test]
    fn above_limit() {
        assert_eq!(
            summarize_sizes(&[2, 4], 5),
            Ok(SizeSummary {
                total_bytes: 6,
                exceeds_limit: true,
            })
        );
    }

    #[test]
    fn overflow() {
        assert_eq!(summarize_sizes(&[u64::MAX, 1], u64::MAX), Err(SizeOverflow));
    }
}
