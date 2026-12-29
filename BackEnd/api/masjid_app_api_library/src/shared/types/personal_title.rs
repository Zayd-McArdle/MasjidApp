use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum PersonalTitle {
    Mr,
    Mrs,
    Ms,
}

impl fmt::Display for PersonalTitle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Mr => "Mr",
            Self::Mrs => "Mrs",
            Self::Ms => "Ms",
        })
    }
}

impl FromStr for PersonalTitle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Mr" => Ok(Self::Mr),
            "Mrs" => Ok(Self::Mrs),
            "Ms" => Ok(Self::Ms),
            _ => Err(format!(
                "Failed to parse string '{s}' for enum PersonalTitle"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_personal_title_string_conversion() {
        let test_cases = [
            (PersonalTitle::Mr, "Mr"),
            (PersonalTitle::Mrs, "Mrs"),
            (PersonalTitle::Ms, "Ms"),
        ];

        for (value, text) in test_cases {
            assert_eq!(value.to_string(), text);
            assert!(matches!(PersonalTitle::from_str(text), Ok(parsed) if parsed == value));
        }

        assert!(PersonalTitle::from_str("mr").is_err());
    }
}
