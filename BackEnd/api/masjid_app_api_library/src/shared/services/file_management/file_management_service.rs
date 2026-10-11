use async_trait::async_trait;
use std::io::ErrorKind;

use crate::shared::services::file_management::{
    file_deletion::{error::FileDeletionError, service::FileDeletionService},
    file_upload::{error::FileUploadError, service::FileUploadService},
};

const BAD_PATH_CHARS: &'static [char] = &['<', '>', ':', '"', '|', '?', '*'];
const BAD_END_PATH_CHARS: &'static [char] = &['\\', '/'];

pub(super) struct FileManagementServiceImpl;

#[async_trait]
impl FileUploadService for FileManagementServiceImpl {
    async fn upload(&self, files: Vec<&[u8]>) -> Result<(), FileUploadError> {
        todo!()
    }
}
#[inline]
fn is_bad_path(path: &str) -> bool {
    path.is_empty() || path.contains(BAD_PATH_CHARS) || path.ends_with(BAD_END_PATH_CHARS)
}
#[async_trait]
impl FileDeletionService for FileManagementServiceImpl {
    async fn delete(&self, dir: &str, ids: &[u64]) -> Result<(), FileDeletionError> {
        match (is_bad_path(dir), ids.is_empty()) {
            (true, true) => Err(FileDeletionError::InvalidInput {
                invalid_path: Some(dir.to_owned()),
                invalid_ids: Some(ids.to_owned()),
            }),
            (true, false) => Err(FileDeletionError::InvalidInput {
                invalid_path: Some(dir.to_owned()),
                invalid_ids: None,
            }),
            (false, true) => Err(FileDeletionError::InvalidInput {
                invalid_path: None,
                invalid_ids: Some(ids.to_owned()),
            }),
            (false, false) => Ok(()),
        }?;
        let paths: Box<[String]> = ids
            .into_iter()
            .map(move |id| format!("{dir}/{id}"))
            .filter(move |path| matches!(std::fs::exists(path), Ok(true)))
            .collect();
        for path in paths {
            tracing::debug!(directory_path = ?path, "deleting directory");
            if let Err(err) = tokio::fs::remove_dir_all(&path).await {
                if err.kind() == ErrorKind::NotADirectory {
                    tracing::debug!(file_path = ?path, "deleting file");
                    tokio::fs::remove_dir(&path).await?;
                    tracing::info!(file_path = ?path, "deleted file successfully");
                }
                tracing::warn!(error = ?err, "failed to delete directory");
                return Err(FileDeletionError::from(err));
            }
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
                std::fs::create_dir(good_path);
                if test_case.dir == good_path_with_file {
                    std::fs::File::create(&good_path_with_file);
                }
            }
            let actual_result = service.delete(test_case.dir, test_case.ids).await;
            assert_eq!(test_case.expected_result, actual_result);
        }
    }
}
