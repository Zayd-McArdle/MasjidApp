pub struct File {
    pub file_id: u64,
    pub file_name: String,
    pub file_type: String,
    pub content: Vec<u8>,
    pub event_id: Option<u64>,
    pub feedback_id: Option<u64>,
}
