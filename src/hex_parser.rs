use std::fmt;

#[derive(Debug)]
pub enum ColorError {
    InvalidHexColor(String),
}

impl fmt::Display for ColorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ColorError::InvalidHexColor(msg) => write!(f, "Invalid hex color: {}", msg),
        }
    }
}

impl std::error::Error for ColorError {}

/// Parse a hex color string into RGB bytes
/// Accepts colors with or without # prefix (e.g., "92bbff" or "#92bbff")
/// Case-insensitive
pub fn parse_hex_color(input: &str) -> Result<(u8, u8, u8), ColorError> {
    // Strip optional '#' prefix
    let hex = input.strip_prefix('#').unwrap_or(input);

    // Check length
    if hex.len() != 6 {
        return Err(ColorError::InvalidHexColor(format!(
            "expected 6 hex digits, got {}",
            hex.len()
        )));
    }

    // Parse each component (2 chars = 1 byte)
    let r = u8::from_str_radix(&hex[0..2], 16)
        .map_err(|_| ColorError::InvalidHexColor(format!("invalid red component: {}", &hex[0..2])))?;
    let g = u8::from_str_radix(&hex[2..4], 16)
        .map_err(|_| ColorError::InvalidHexColor(format!("invalid green component: {}", &hex[2..4])))?;
    let b = u8::from_str_radix(&hex[4..6], 16)
        .map_err(|_| ColorError::InvalidHexColor(format!("invalid blue component: {}", &hex[4..6])))?;

    Ok((r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_hex() {
        assert_eq!(parse_hex_color("92bbff").unwrap(), (0x92, 0xbb, 0xff));
        assert_eq!(parse_hex_color("#92bbff").unwrap(), (0x92, 0xbb, 0xff));
        assert_eq!(parse_hex_color("92BBFF").unwrap(), (0x92, 0xbb, 0xff));
        assert_eq!(parse_hex_color("#92BBFF").unwrap(), (0x92, 0xbb, 0xff));
    }

    #[test]
    fn test_parse_boundary_values() {
        assert_eq!(parse_hex_color("000000").unwrap(), (0, 0, 0));
        assert_eq!(parse_hex_color("ffffff").unwrap(), (255, 255, 255));
        assert_eq!(parse_hex_color("FFFFFF").unwrap(), (255, 255, 255));
    }

    #[test]
    fn test_parse_invalid_length() {
        assert!(parse_hex_color("fff").is_err());
        assert!(parse_hex_color("fffffff").is_err());
        assert!(parse_hex_color("").is_err());
    }

    #[test]
    fn test_parse_invalid_characters() {
        assert!(parse_hex_color("gggggg").is_err());
        assert!(parse_hex_color("12345g").is_err());
        assert!(parse_hex_color("zzz123").is_err());
    }
}
