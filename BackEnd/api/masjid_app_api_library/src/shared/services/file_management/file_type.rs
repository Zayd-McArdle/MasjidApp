use std::fmt::Display;
///Used for specifying the specific directory for particular file
pub enum FileType {
    Image,
}

const IMAGE: &'static str = "images";

impl Display for FileType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let file_type_str = match self {
            FileType::Image => IMAGE,
        };
        write!(f, "{}", file_type_str)
    }
}
