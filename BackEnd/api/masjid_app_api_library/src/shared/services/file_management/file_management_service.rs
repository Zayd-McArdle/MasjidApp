use async_trait::async_trait;
use std::fs;
use std::io::ErrorKind;
use tokio::io::AsyncWriteExt;

use crate::shared::services::file_management::deletion_directory::DeletionDirectory;
use crate::shared::services::file_management::{
    file_deletion::{error::FileDeletionError, service::FileDeletionService},
    file_upload::{error::FileUploadError, service::FileUploadService},
    upload_directory::UploadDirectory,
};

const BAD_PATH_CHARS: &'static [char] = &['<', '>', ':', '"', '|', '?', '*'];
const BAD_END_PATH_CHARS: &'static [char] = &['\\', '/'];

pub(super) struct FileManagementServiceImpl;

#[async_trait]
impl FileUploadService for FileManagementServiceImpl {
    async fn upload(&self, upload_directory: UploadDirectory) -> Result<(), FileUploadError> {
        let path = upload_directory.get_path();
        if matches!(fs::exists(&path), Ok(false)) {
            tokio::fs::create_dir_all(&path).await.map_err(move |err| {
                if let ErrorKind::PermissionDenied = err.kind() {
                    FileUploadError::InvalidPermissions
                } else {
                    let unknown_error = err.kind();
                    tracing::error!(?unknown_error, ?path, "Unable to create directory");
                    FileUploadError::Unknown(unknown_error)
                }
            })?;
        }
        let file_id: u64 = 1;
        for file in upload_directory.files {
            let file_path = upload_directory.get_file_path(&file_id.to_string());
            tokio::fs::write(file_path, file)
                .await
                .map_err(move |err| match err.kind() {
                    ErrorKind::PermissionDenied => {}
                    ErrorKind::InvalidInput => {}
                    ErrorKind::InvalidData => {}
                    ErrorKind::StorageFull => {}
                    ErrorKind::FileTooLarge => {}
                    ErrorKind::InvalidFilename => {}
                    ErrorKind::UnexpectedEof => {}
                    ErrorKind::OutOfMemory => {}
                });
        }
        Ok(())
    }
}
#[async_trait]
impl FileDeletionService for FileManagementServiceImpl {
    async fn delete(&self, feature_directory: DeletionDirectory) -> Result<(), FileDeletionError> {
        let paths: Box<[String]> =
            feature_directory
                .try_into()
                .map_err(|_| FileDeletionError::InvalidInput {
                    invalid_ids: None,
                    invalid_path: Some("".to_owned()),
                })?;
        for path in paths {
            tracing::debug!(directory_path = ?path, "deleting directory");
            tokio::fs::remove_dir_all(&path).await?;
            tracing::info!(directory_path = ?path, "deleted directory successfully");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn file_deletion_service_delete() {
        struct TestCase<'a> {
            description: &'static str,
            dir: &'static str,
            ids: &'a [u64],
            expected_result: Result<(), FileDeletionError>,
        }
        let good_path = "test_dir";
        let good_path_with_file = "test_dir/test.txt";
        let good_ids = [1, 2, 3, 4];
        let test_cases = [
            TestCase {
                description: "When a bad path is injected, I should receive an error",
                dir: "",
                ids: &good_ids,
                expected_result: Err(FileDeletionError::InvalidInput {
                    invalid_path: Some("".to_owned()),
                    invalid_ids: None,
                }),
            },
            TestCase {
                description: "When no id is injected, I should receive an error",
                dir: good_path,
                ids: &[],
                expected_result: Err(FileDeletionError::InvalidInput {
                    invalid_path: None,
                    invalid_ids: Some(vec![]),
                }),
            },
            TestCase {
                description: "When a path is a file and deletion succeeds, I should get no error",
                dir: good_path_with_file,
                ids: &good_ids,
                expected_result: Ok(()),
            },
            TestCase {
                description: "When a path is a directory, and deletion succeeds, I should get no error",
                dir: good_path,
                ids: &good_ids,
                expected_result: Ok(()),
            },
        ];
        for test_case in test_cases {
            eprintln!("{}", test_case.description);
            let service = FileManagementServiceImpl;
            if test_case.dir.starts_with(good_path) {
                std::fs::create_dir(good_path).unwrap();
                if test_case.dir == good_path_with_file {
                    std::fs::File::create(&good_path_with_file).unwrap();
                }
            }
            let actual_result = service.delete(test_case.dir, test_case.ids).await;
            if test_case.dir.starts_with(good_path) {
                if test_case.dir == good_path_with_file {
                    std::fs::remove_file(good_path_with_file).unwrap();
                }
                std::fs::remove_dir(good_path).unwrap();
            }
            assert_eq!(test_case.expected_result, actual_result);
        }
    }
}
