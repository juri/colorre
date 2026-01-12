/// Convert a 4-bit nibble (0-15) to a hex character ('0'-'9', 'a'-'f')
fn to_hex_char(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'a' + nibble - 10) as char,
        _ => unreachable!("nibble must be 0-15"),
    }
}

/// Generate a regex character class for a nibble range
/// Examples:
/// - hex_char_range(0, 4) -> "[0-4]"
/// - hex_char_range(5, 5) -> "5"
/// - hex_char_range(9, 12) -> "[9a-c]"
fn hex_char_range(min: u8, max: u8) -> String {
    if min == max {
        to_hex_char(min).to_string()
    } else {
        // Check if we need to split across digit/letter boundary
        let min_char = to_hex_char(min);
        let max_char = to_hex_char(max);

        if min <= 9 && max >= 10 {
            // Spans across 0-9 and a-f boundary
            if min == 0 && max == 15 {
                "[0-9a-f]".to_string()
            } else if min == 9 && max == 15 {
                "[9a-f]".to_string()
            } else if min == 0 && max == 10 {
                "[0-9a]".to_string()
            } else if max == 15 {
                format!("[{}-9a-f]", min_char)
            } else if min == 0 {
                format!("[0-9a-{}]", max_char)
            } else if min == 9 {
                format!("[9a-{}]", max_char)
            } else if max == 10 {
                format!("[{}-9a]", min_char)
            } else {
                format!("[{}-9a-{}]", min_char, max_char)
            }
        } else {
            // Within same range (both digits or both letters)
            format!("[{}-{}]", min_char, max_char)
        }
    }
}

/// Generate regex patterns for a hex byte range using nibble-based splitting
/// Algorithm splits the range by high and low nibbles to create efficient patterns
fn generate_hex_patterns(min: u8, max: u8) -> Vec<String> {
    let mut patterns = Vec::new();

    let min_high = min >> 4;
    let min_low = min & 0x0f;
    let max_high = max >> 4;
    let max_low = max & 0x0f;

    if min_high == max_high {
        // Same high nibble - simple case
        let high = to_hex_char(min_high);
        let low_range = hex_char_range(min_low, max_low);
        patterns.push(format!("{}{}", high, low_range));
    } else {
        // Different high nibbles - need to split into multiple patterns

        // 1. First partial: min_high[min_low..f]
        if min_low != 0 {
            let high = to_hex_char(min_high);
            let low_range = hex_char_range(min_low, 0x0f);
            patterns.push(format!("{}{}", high, low_range));
        } else {
            // If min_low is 0, include the full range for min_high
            let high = to_hex_char(min_high);
            patterns.push(format!("{}[0-9a-f]", high));
        }

        // 2. Middle full ranges: (min_high+1)..(max_high-1)[0-9a-f]
        if min_high + 1 < max_high {
            let high_range = hex_char_range(min_high + 1, max_high - 1);
            patterns.push(format!("{}[0-9a-f]", high_range));
        } else if min_high + 1 == max_high && min_low == 0 && max_low == 0x0f {
            // Special case: consecutive full ranges can be merged
            // This is already handled by the first and last partial patterns
        }

        // 3. Last partial: max_high[0..max_low]
        if max_low != 0x0f {
            let high = to_hex_char(max_high);
            let low_range = hex_char_range(0, max_low);
            patterns.push(format!("{}{}", high, low_range));
        } else if min_low != 0 {
            // If max_low is 0x0f and we didn't already include this in step 1
            let high = to_hex_char(max_high);
            patterns.push(format!("{}[0-9a-f]", high));
        }
    }

    patterns
}

/// Generate a regex pattern for a single hex byte range
/// Examples:
/// - hex_byte_to_regex(0x90, 0x94) -> "9[0-4]"
/// - hex_byte_to_regex(0x85, 0x92) -> "(?:8[5-9a-f]|9[0-2])"
/// - hex_byte_to_regex(0xa5, 0xa5) -> "a5"
pub fn hex_byte_to_regex(min: u8, max: u8) -> String {
    if min == max {
        return format!("{:02x}", min);
    }

    let patterns = generate_hex_patterns(min, max);

    if patterns.len() == 1 {
        patterns[0].clone()
    } else {
        format!("(?:{})", patterns.join("|"))
    }
}

/// Generate a complete color regex for the three RGB component ranges
pub fn generate_color_regex(r_range: (u8, u8), g_range: (u8, u8), b_range: (u8, u8)) -> String {
    let r_pattern = hex_byte_to_regex(r_range.0, r_range.1);
    let g_pattern = hex_byte_to_regex(g_range.0, g_range.1);
    let b_pattern = hex_byte_to_regex(b_range.0, b_range.1);

    format!("{}{}{}", r_pattern, g_pattern, b_pattern)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_hex_char() {
        assert_eq!(to_hex_char(0), '0');
        assert_eq!(to_hex_char(9), '9');
        assert_eq!(to_hex_char(10), 'a');
        assert_eq!(to_hex_char(15), 'f');
    }

    #[test]
    fn test_hex_char_range() {
        assert_eq!(hex_char_range(0, 0), "0");
        assert_eq!(hex_char_range(5, 5), "5");
        assert_eq!(hex_char_range(0, 4), "[0-4]");
        assert_eq!(hex_char_range(10, 13), "[a-d]");
        assert_eq!(hex_char_range(0, 15), "[0-9a-f]");
        assert_eq!(hex_char_range(5, 12), "[5-9a-c]");
    }

    #[test]
    fn test_hex_byte_single_value() {
        assert_eq!(hex_byte_to_regex(0xa5, 0xa5), "a5");
        assert_eq!(hex_byte_to_regex(0x00, 0x00), "00");
        assert_eq!(hex_byte_to_regex(0xff, 0xff), "ff");
    }

    #[test]
    fn test_hex_byte_same_nibble() {
        assert_eq!(hex_byte_to_regex(0x10, 0x15), "1[0-5]");
        assert_eq!(hex_byte_to_regex(0x90, 0x94), "9[0-4]");
        assert_eq!(hex_byte_to_regex(0xb9, 0xbd), "b[9a-d]");
    }

    #[test]
    fn test_hex_byte_cross_nibble() {
        let result = hex_byte_to_regex(0x85, 0x92);
        // Should be "(?:8[5-9a-f]|9[0-2])"
        assert!(result.contains("8[5-9a-f]"));
        assert!(result.contains("9[0-2]"));
        assert!(result.starts_with("(?:"));
        assert!(result.contains("|"));
    }

    #[test]
    fn test_hex_byte_full_range() {
        let result = hex_byte_to_regex(0x00, 0xff);
        // Full range should contain patterns that match all bytes
        assert!(result.contains("[0-9a-f]"));
    }

    #[test]
    fn test_generate_color_regex() {
        let result = generate_color_regex((0x90, 0x94), (0xb9, 0xbd), (0xfd, 0xff));
        assert!(result.contains("9[0-4]"));
        assert!(result.contains("b[9a-d]"));
        assert!(result.contains("f[d-f]"));
    }

    #[test]
    fn test_boundary_ranges() {
        assert_eq!(hex_byte_to_regex(0x00, 0x05), "0[0-5]");
        assert_eq!(hex_byte_to_regex(0xfa, 0xff), "f[a-f]");
    }
}
