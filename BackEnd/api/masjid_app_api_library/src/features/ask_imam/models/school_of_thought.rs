use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

#[derive(Debug, Deserialize, Serialize, Clone, Copy, Eq, PartialEq)]
pub enum SchoolOfThought {
    Hanafi,
    Shaafi,
    Maliki,
    Hanbali,
}

impl fmt::Display for SchoolOfThought {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Hanafi => "Hanafi",
            Self::Shaafi => "Shaafi",
            Self::Maliki => "Maliki",
            Self::Hanbali => "Hanbali",
        })
    }
}

impl FromStr for SchoolOfThought {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Hanafi" => Ok(Self::Hanafi),
            "Shaafi" => Ok(Self::Shaafi),
            "Maliki" => Ok(Self::Maliki),
            "Hanbali" => Ok(Self::Hanbali),
            _ => Err(format!(
                "Failed to parse string '{s}' for enum SchoolOfThought"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_school_of_thought_string_conversion() {
        let test_cases = [
            (SchoolOfThought::Hanafi, "Hanafi"),
            (SchoolOfThought::Shaafi, "Shaafi"),
            (SchoolOfThought::Maliki, "Maliki"),
            (SchoolOfThought::Hanbali, "Hanbali"),
        ];

        for (value, text) in test_cases {
            assert_eq!(value.to_string(), text);
            assert!(matches!(SchoolOfThought::from_str(text), Ok(parsed) if parsed == value));
        }

        assert!(SchoolOfThought::from_str("hanafi").is_err());
    }
}
