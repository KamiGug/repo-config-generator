#[cfg(test)]
mod tests;

use bon::Builder;
use std::cell::OnceCell;
use super::VersionOption;

use super::LangOptionsTrait;

const LATEST_VERSION : &str = "1.97";

#[derive(Debug, PartialEq, PartialOrd)]
pub enum Edition {
    E2015,
    E2018,
    E2021,
    E2024,
}

#[derive(Debug, PartialEq)]
pub enum FormatterOption {
    RustFmt,
    None
}

#[derive(Debug, PartialEq)]
pub enum LinterOption {
    Clippy,
    None
}

#[derive(Debug, PartialEq)]
pub enum StaticAnalysisOption {
    None
}


#[derive(Debug, PartialEq)]
pub enum RefactorerOption {
    None
}

#[derive(Builder)]
pub struct RustOptions {
    #[builder(default = "rust".to_string())]
    name: String,
    #[builder(default = ".".to_string())]
    path: String,
    #[builder(default = VersionOption::Latest)]
    version: VersionOption,
    #[builder(default = Edition::E2024)]
    edition: Edition,
    #[builder(default = FormatterOption::RustFmt)]
    formatter: FormatterOption,
    #[builder(default = LinterOption::Clippy)]
    linter: LinterOption,
    #[builder(default = vec![])]
    static_analyzers: Vec<StaticAnalysisOption>,
    #[builder(default = RefactorerOption::None)]
    refactorer: RefactorerOption,

    actual_version: OnceCell<String>,
}

impl RustOptions {
    fn get_edition(&self) -> &Edition {
        &self.edition
    }
}

impl LangOptionsTrait for RustOptions {
    type Formatter = FormatterOption;
    type Linter = LinterOption;
    type StaticAnalyzer = StaticAnalysisOption;
    type Refactorer = RefactorerOption;

    fn get_name(&self) -> &str {
        &self.name
    }
    fn get_path(&self) -> &str {
        &self.path
    }
    fn get_formatter(&self) -> &FormatterOption {
        &self.formatter
    }
    fn get_linter(&self) -> &Self::Linter {
        &self.linter
    }
    fn get_refactorer(&self) -> &Self::Refactorer {
        &self.refactorer
    }
    fn get_static_analyzers(&self) -> impl Iterator<Item = &Self::StaticAnalyzer> {
        self.static_analyzers.iter()
    }
    fn get_latest_version() -> String {
        //TODO: check latest php version with a fallback to that
        LATEST_VERSION.to_string()
    }
    fn version(&self) -> &VersionOption {
        &self.version
    }
    fn actual_version(&self) -> &OnceCell<String> {
        &self.actual_version
    }
}
