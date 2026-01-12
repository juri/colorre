/// Calculate the range for a color component with the given accuracy
/// Returns (min, max) tuple with values clamped to [0, 255]
pub fn calculate_range(value: u8, accuracy: u8) -> (u8, u8) {
    let lower = value.saturating_sub(accuracy);
    let upper = value.saturating_add(accuracy);
    (lower, upper)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range_no_boundaries() {
        assert_eq!(calculate_range(128, 10), (118, 138));
        assert_eq!(calculate_range(0x92, 2), (0x90, 0x94));
    }

    #[test]
    fn test_range_lower_boundary() {
        assert_eq!(calculate_range(0, 5), (0, 5));
        assert_eq!(calculate_range(3, 5), (0, 8));
        assert_eq!(calculate_range(10, 20), (0, 30));
    }

    #[test]
    fn test_range_upper_boundary() {
        assert_eq!(calculate_range(255, 5), (250, 255));
        assert_eq!(calculate_range(252, 5), (247, 255));
        assert_eq!(calculate_range(200, 100), (100, 255));
    }

    #[test]
    fn test_range_zero_accuracy() {
        assert_eq!(calculate_range(128, 0), (128, 128));
        assert_eq!(calculate_range(0, 0), (0, 0));
        assert_eq!(calculate_range(255, 0), (255, 255));
    }

    #[test]
    fn test_range_large_accuracy() {
        assert_eq!(calculate_range(128, 200), (0, 255));
        assert_eq!(calculate_range(50, 100), (0, 150));
    }
}
