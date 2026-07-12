//! Core Luhn algorithm: digit parsing, validation and check-digit generation.

use std::fmt;

/// Failures that can occur while reading a digit string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LuhnError {
    /// Nothing but separators was supplied.
    Empty,
    /// A character outside `0-9`, space and hyphen appeared.
    InvalidChar(char),
}

impl fmt::Display for LuhnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LuhnError::Empty => f.write_str("input contains no digits"),
            LuhnError::InvalidChar(c) => write!(f, "unexpected character {c:?}"),
        }
    }
}

impl std::error::Error for LuhnError {}

/// Read a user string into digits, skipping spaces and hyphens.
pub fn parse_digits(input: &str) -> Result<Vec<u8>, LuhnError> {
    let mut digits = Vec::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '0'..='9' => digits.push(ch as u8 - b'0'),
            ' ' | '-' => continue,
            other => return Err(LuhnError::InvalidChar(other)),
        }
    }
    if digits.is_empty() {
        return Err(LuhnError::Empty);
    }
    Ok(digits)
}

/// Double a digit and fold two-digit results back into a single digit.
fn double(digit: u8) -> u8 {
    let doubled = digit * 2;
    if doubled > 9 {
        doubled - 9
    } else {
        doubled
    }
}

/// Weighted sum for a complete number: every second digit from the right is doubled.
pub fn checksum(digits: &[u8]) -> u32 {
    digits
        .iter()
        .rev()
        .enumerate()
        .map(|(idx, &digit)| if idx % 2 == 1 { double(digit) } else { digit })
        .map(u32::from)
        .sum()
}

/// True when the trailing digit satisfies the checksum.
pub fn is_valid(digits: &[u8]) -> bool {
    !digits.is_empty() && checksum(digits) % 10 == 0
}

/// Weighted sum for a payload whose check digit is still missing.
fn payload_sum(digits: &[u8]) -> u32 {
    digits
        .iter()
        .rev()
        .enumerate()
        .map(|(idx, &digit)| if idx % 2 == 0 { double(digit) } else { digit })
        .map(u32::from)
        .sum()
}

/// Digit that makes `payload` pass the checksum once appended.
pub fn check_digit(payload: &[u8]) -> u8 {
    let remainder = payload_sum(payload) % 10;
    ((10 - remainder) % 10) as u8
}

/// Return the payload followed by its check digit.
pub fn complete(payload: &[u8]) -> Vec<u8> {
    let mut digits = payload.to_vec();
    digits.push(check_digit(payload));
    digits
}

/// Render digits as one unbroken string.
pub fn render(digits: &[u8]) -> String {
    digits.iter().map(|digit| char::from(b'0' + digit)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_grouped_input() {
        let digits = parse_digits("7992 7398 71").unwrap();
        assert_eq!(digits.len(), 10);
    }

    #[test]
    fn rejects_letters() {
        assert_eq!(parse_digits("7992x"), Err(LuhnError::InvalidChar('x')));
    }

    #[test]
    fn rejects_separators_only() {
        assert_eq!(parse_digits(" - "), Err(LuhnError::Empty));
    }

    #[test]
    fn known_valid_number() {
        assert!(is_valid(&parse_digits("79927398713").unwrap()));
    }

    #[test]
    fn known_invalid_number() {
        assert!(!is_valid(&parse_digits("79927398710").unwrap()));
    }

    #[test]
    fn generates_expected_digit() {
        assert_eq!(check_digit(&parse_digits("7992739871").unwrap()), 3);
    }

    #[test]
    fn round_trips_through_complete() {
        let payload = parse_digits("4539 1488 0343 646").unwrap();
        assert!(is_valid(&complete(&payload)));
    }
}
