//! Core planning primitives for segmented downloads.
//! The HTTP engine must verify that the origin honors Range requests first.

use std::ops::RangeInclusive;

pub mod http;

/// Maximum number of concurrent HTTP connections exposed by the product.
pub const MAX_CONNECTIONS: usize = 128;

/// A contiguous, inclusive byte range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub index: usize,
    pub bytes: RangeInclusive<u64>,
}

/// Split a non-empty file into balanced, contiguous, non-overlapping segments.
/// The requested count is clamped to 1..=128 and to the file size.
pub fn plan_segments(total_size: u64, connections: usize) -> Vec<Segment> {
    if total_size == 0 {
        return Vec::new();
    }

    let byte_count = usize::try_from(total_size).unwrap_or(usize::MAX);
    let count = connections.clamp(1, MAX_CONNECTIONS).min(byte_count);
    let base = total_size / count as u64;
    let remainder = total_size % count as u64;
    let mut next_start = 0_u64;
    let mut segments = Vec::with_capacity(count);

    for index in 0..count {
        let extra = u64::from((index as u64) < remainder);
        let end = next_start + base + extra - 1;
        segments.push(Segment {
            index,
            bytes: next_start..=end,
        });
        next_start = end + 1;
    }

    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_cover_file_without_gaps_or_overlap() {
        let segments = plan_segments(1_000, 7);
        assert_eq!(segments.len(), 7);
        assert_eq!(*segments.first().unwrap().bytes.start(), 0);
        assert_eq!(*segments.last().unwrap().bytes.end(), 999);
        for pair in segments.windows(2) {
            assert_eq!(*pair[0].bytes.end() + 1, *pair[1].bytes.start());
        }
        assert_eq!(
            segments
                .iter()
                .map(|s| s.bytes.end() - s.bytes.start() + 1)
                .sum::<u64>(),
            1_000
        );
    }

    #[test]
    fn requested_connections_are_capped_at_128() {
        assert_eq!(plan_segments(10_000, 999).len(), MAX_CONNECTIONS);
    }

    #[test]
    fn cannot_create_more_segments_than_bytes() {
        assert_eq!(plan_segments(3, 128).len(), 3);
    }

    #[test]
    fn zero_length_file_has_no_segments() {
        assert!(plan_segments(0, 8).is_empty());
    }

    #[test]
    fn zero_connections_becomes_one() {
        assert_eq!(plan_segments(8, 0).len(), 1);
    }
}
