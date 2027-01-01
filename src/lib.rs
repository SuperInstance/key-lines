//! Parse dianoia first-space stdout and refuse JSON.
//!
//! The `dianoia` binary prints a key, one space, and a value. Split on
//! the first space only. Do not expect JSON from that binary.
//!
//! ```
//! use key_lines::parse_line;
//!
//! let line = parse_line("world bandit").unwrap();
//! assert_eq!(line.key, "world");
//! assert_eq!(line.value, "bandit");
//! assert!(parse_line("{\"world\":\"bandit\"}").is_err());
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// One stdout line: key, then the remainder after the first space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyLine {
    pub key: String,
    pub value: String,
}

/// Why a line or stdout block was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingSpace,
    Json,
    EmptyKey,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty line"),
            ParseError::MissingSpace => write!(f, "line has no first space"),
            ParseError::Json => write!(f, "JSON refused"),
            ParseError::EmptyKey => write!(f, "empty key"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parse one dianoia stdout line. Split on the first space only.
///
/// `world bandit` yields key `world` and value `bandit`. A JSON object
/// or array refuses.
pub fn parse_line(line: &str) -> Result<KeyLine, ParseError> {
    let line = line.trim_end_matches(['\r', '\n']);
    if line.trim().is_empty() {
        return Err(ParseError::Empty);
    }
    let trimmed = line.trim_start();
    if looks_like_json(trimmed) {
        return Err(ParseError::Json);
    }
    let Some((key, value)) = line.split_once(' ') else {
        return Err(ParseError::MissingSpace);
    };
    if key.is_empty() {
        return Err(ParseError::EmptyKey);
    }
    if looks_like_json(value.trim_start()) {
        return Err(ParseError::Json);
    }
    Ok(KeyLine {
        key: key.to_string(),
        value: value.to_string(),
    })
}

/// Parse every non-empty stdout line. JSON anywhere refuses the block.
pub fn parse_stdout(text: &str) -> Result<Vec<KeyLine>, ParseError> {
    let trimmed = text.trim_start();
    if looks_like_json(trimmed) {
        return Err(ParseError::Json);
    }
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        out.push(parse_line(line)?);
    }
    if out.is_empty() {
        return Err(ParseError::Empty);
    }
    Ok(out)
}

fn looks_like_json(text: &str) -> bool {
    let text = text.trim();
    text.starts_with('{') || text.starts_with('[')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_bandit_yields_key_world_value_bandit() {
        let line = parse_line("world bandit").unwrap();
        assert_eq!(line.key, "world");
        assert_eq!(line.value, "bandit");
    }

    #[test]
    fn json_object_refuses() {
        assert_eq!(parse_line("{\"world\":\"bandit\"}"), Err(ParseError::Json));
        assert_eq!(
            parse_stdout("{\"world\":\"bandit\"}\n"),
            Err(ParseError::Json)
        );
    }

    #[test]
    fn split_on_first_space_only() {
        let line = parse_line("identity-after abc def").unwrap();
        assert_eq!(line.key, "identity-after");
        assert_eq!(line.value, "abc def");
    }

    #[test]
    fn missing_space_refuses() {
        assert_eq!(parse_line("world"), Err(ParseError::MissingSpace));
    }

    #[test]
    fn json_array_refuses() {
        assert_eq!(parse_line("[1, 2]"), Err(ParseError::Json));
    }
}
