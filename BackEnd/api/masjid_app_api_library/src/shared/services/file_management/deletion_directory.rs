use crate::shared::{
    services::file_management::file_type::FileType, types::feature_type::FeatureType,
};

pub struct DeletionDirectory {
    feature_type: FeatureType,
    file_type: FileType,
    file_ids: Box<[u64]>,
}
impl TryInto<Box<[String]>> for DeletionDirectory {
    type Error = ();

    fn try_into(self) -> Result<Box<[String]>, Self::Error> {
        if self.file_ids.is_empty() {
            return Err(());
        }
        Ok(self
            .file_ids
            .into_iter()
            .map(move |file_id| format!("{}/{}/{}", self.feature_type, self.file_type, file_id))
            .collect())
    }
}
