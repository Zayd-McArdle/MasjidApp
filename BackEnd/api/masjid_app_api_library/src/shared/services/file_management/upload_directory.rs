use crate::shared::types::feature_type::FeatureType;

pub struct UploadDirectory {
    feature_type: FeatureType,
    directory_id: u64,
    pub files: Vec<Vec<u8>>,
}
impl UploadDirectory {
    pub fn get_path(&self) -> String {
        format!("{}/{}", self.feature_type.to_string(), self.directory_id)
    }
    pub fn get_file_path(&self, file_id: &str) -> String {
        format!(
            "{}/{}/{}",
            self.feature_type.to_string(),
            self.directory_id,
            file_id
        )
    }
}
