use std::path::Path;

pub mod json;
pub mod nix;
pub mod toml;
pub mod yaml;
pub mod lines;

trait FormatParser {
    fn get_format(&self) -> &str;
    fn get_file_path(&self) -> &Path;
    fn enforce(path: &str, value: &str) -> Result<(), String>;
}
