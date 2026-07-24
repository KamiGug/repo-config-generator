use std::cell::OnceCell;

use crate::options::lang::{php::{PhpOptions}, rust::RustOptions};

mod php;
mod rust;

#[derive(Debug, PartialEq)]
pub enum VersionOption {
    Passed(String),
    Latest,
}

pub trait LangOptionsTrait {
    type Formatter;
    type Linter;
    type StaticAnalyzer;
    type Refactorer;

    fn get_name(&self) -> &str;
    fn get_path(&self) -> &str;
    fn get_version(&self) -> &str {
        self.actual_version()
            .get_or_init(|| match self.version() {
                VersionOption::Passed(version) => version.clone(),
                VersionOption::Latest => Self::get_latest_version(),
            })
    }
    fn get_formatter(&self) -> &Self::Formatter;
    fn get_linter(&self) -> &Self::Linter;
    fn get_static_analyzers(&self) -> impl Iterator<Item = &Self::StaticAnalyzer>;
    fn get_refactorer(&self) -> &Self::Refactorer;
    fn get_latest_version() -> String;

    fn version(&self) -> &VersionOption;
    fn actual_version(&self) -> &OnceCell<String>;
}

pub enum LangOptionsEnum {
    Php(PhpOptions),
    Rust(RustOptions),
}

// consider if
// pub enum LangOptions {
//     Php(PhpOptions),
//     Rust(RustOptions),
// }
