use std::io::ErrorKind;

pub enum FileUploadError {
    DirectoryAlreadyExists,
    FileAlreadyExists,
    FileTooLarge,
    InvalidData,
    InvalidPermissions,
    Unknown(ErrorKind),
}
impl From<ErrorKind> for FileUploadError {
    fn from(value: ErrorKind) -> Self {
        match value {
            ErrorKind::PermissionDenied => Self::InvalidPermissions,
            ErrorKind::AlreadyExists => {}
            ErrorKind::StaleNetworkFileHandle => {}
            ErrorKind::InvalidData => Self::InvalidData,
            ErrorKind::FileTooLarge => Self::FileTooLarge,
        }
    }
}
