use std::sync::Arc;

use crate::shared::services::file_management::{
    deletion_directory::DeletionDirectory, file_deletion::error::FileDeletionError,
    file_management_service::FileManagementServiceImpl,
};
use async_trait::async_trait;
use mockall::automock;

#[automock]
#[async_trait]
pub trait FileDeletionService: Send + Sync {
    async fn delete(&self, feature_directory: DeletionDirectory) -> Result<(), FileDeletionError>;
}

pub fn new_file_deletion_service() -> Arc<dyn FileDeletionService> {
    Arc::new(FileManagementServiceImpl)
}
