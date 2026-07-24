use std::path::PathBuf;

use super::FormatParser;


pub struct JsonParser {
    pub path : PathBuf,
}

impl FormatParser for JsonParser {
    fn get_format(&self) -> &str {
        "json"
    }

    fn get_file_path(&self) -> &std::path::Path {
        &self.path
    }

    fn enforce(path: &str, value: &str) -> Result<(), String> {
        todo!()
    }
}
