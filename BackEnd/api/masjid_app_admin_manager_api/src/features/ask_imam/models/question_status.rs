use serde::Deserialize;
use std::{fmt, str::FromStr};

#[derive(Deserialize)]
pub enum QuestionStatus {
    Unanswered,
    Answered,
}

impl fmt::Display for QuestionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unanswered => "unanswered",
            Self::Answered => "answered",
        })
    }
}

impl FromStr for QuestionStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "unanswered" => Ok(Self::Unanswered),
            "answered" => Ok(Self::Answered),
            _ => Err(format!(
                "Failed to parse string '{s}' for enum QuestionStatus"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_question_status_string_conversion() {
        let test_cases = [
            (QuestionStatus::Unanswered, "unanswered"),
            (QuestionStatus::Answered, "answered"),
        ];

        for (value, text) in test_cases {
            assert_eq!(value.to_string(), text);
            assert!(
                matches!(QuestionStatus::from_str(text), Ok(parsed) if parsed.to_string() == text)
            );
        }

        assert!(QuestionStatus::from_str("Answered").is_err());
    }
}
