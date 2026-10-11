use crate::shared::services::file_management::file_deletion::error::FileDeletionError::Unknown;
use std::io::{Error, ErrorKind};

#[derive(Debug, Eq, PartialEq)]
pub enum FileDeletionError {
    NotFound,
    NotADirectory,
    PermissionDenied,
    InvalidInput {
        invalid_ids: Option<Vec<u64>>,
        invalid_path: Option<String>,
    },
    Unknown(ErrorKind),
}
impl From<ErrorKind> for FileDeletionError {
    #[inline]
    fn from(value: ErrorKind) -> Self {
        match value {
            ErrorKind::NotFound => Self::NotFound,
            ErrorKind::PermissionDenied => Self::PermissionDenied,
            ErrorKind::NotADirectory => Self::NotADirectory,
            ErrorKind::InvalidInput => Self::InvalidInput {
                invalid_ids: None,
                invalid_path: None,
            },
            err => Unknown(err),
        }
    }
}
impl From<Error> for FileDeletionError {
    #[inline]
    fn from(value: Error) -> Self {
        Self::from(value.kind())
    }
}
