//! Hand-rolled argument parsing for the `luhn` binary.

use std::fmt;

/// What the user asked the binary to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Report whether the supplied number passes the checksum.
    Check(String),
    /// Append the missing check digit to the payload.
    Generate(String),
}

/// Argument problems; every variant maps to exit code 2 unless it is help.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    MissingNumber,
    UnknownFlag(String),
    ConflictingFlags,
    HelpRequested,
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::MissingNumber => f.write_str("no number supplied"),
            CliError::UnknownFlag(flag) => write!(f, "unknown flag {flag:?}"),
            CliError::ConflictingFlags => f.write_str("--check and --generate are exclusive"),
            CliError::HelpRequested => f.write_str("usage: luhn <number> [--check|--generate]"),
        }
    }
}

impl std::error::Error for CliError {}

/// Parse arguments into a command, defaulting to `--check`.
pub fn parse(args: &[String]) -> Result<Command, CliError> {
    let mut number: Option<String> = None;
    let mut check = false;
    let mut generate = false;

    for arg in args {
        match arg.as_str() {
            "--check" => check = true,
            "--generate" | "--gen" => generate = true,
            "--help" | "-h" => return Err(CliError::HelpRequested),
            other if other.starts_with('-') => {
                return Err(CliError::UnknownFlag(other.to_string()))
            }
            other => {
                if number.is_some() {
                    return Err(CliError::UnknownFlag(other.to_string()));
                }
                number = Some(other.to_string());
            }
        }
    }

    if check && generate {
        return Err(CliError::ConflictingFlags);
    }

    let number = number.ok_or(CliError::MissingNumber)?;
    if generate {
        Ok(Command::Generate(number))
    } else {
        Ok(Command::Check(number))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(raw: &[&str]) -> Vec<String> {
        raw.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn defaults_to_check() {
        let parsed = parse(&args(&["79927398713"]));
        assert_eq!(parsed, Ok(Command::Check("79927398713".into())));
    }

    #[test]
    fn reads_generate_flag() {
        let parsed = parse(&args(&["7992739871", "--generate"]));
        assert_eq!(parsed, Ok(Command::Generate("7992739871".into())));
    }

    #[test]
    fn rejects_both_modes() {
        let parsed = parse(&args(&["42", "--check", "--gen"]));
        assert_eq!(parsed, Err(CliError::ConflictingFlags));
    }

    #[test]
    fn rejects_missing_number() {
        assert_eq!(parse(&args(&["--check"])), Err(CliError::MissingNumber));
    }

    #[test]
    fn rejects_unknown_flag() {
        let parsed = parse(&args(&["42", "--deep"]));
        assert_eq!(parsed, Err(CliError::UnknownFlag("--deep".into())));
    }
}
