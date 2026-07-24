use bon::Builder;

use std::cell::OnceCell;
use super::LangOptionsTrait;
use super::VersionOption;

const LATEST_VERSION : &str = "8.5";

#[derive(Debug, PartialEq)]
pub enum FormatterOption {
    Codesniffer,
    // CsFixer,
    Mago,
    None
}

#[derive(Debug, PartialEq)]
pub enum LinterOption {
    PhpLint,
    // ParallelLint,
    // BashLint,
}

#[derive(Debug, PartialEq)]
pub enum StaticAnalysisOption {
    Psalm,
    PhpStan,
    Mago,
    None
}

const STATIC_MAGO : StaticAnalysisOption = StaticAnalysisOption::Mago;

#[derive(Debug, PartialEq)]
pub enum RefactorerOption {
    Rector,
    None
}

#[derive(Builder)]
pub struct PhpOptions {
    #[builder(default = "php".to_string())]
    name: String,
    #[builder(default = ".".to_string())]
    path: String,
    #[builder(default = VersionOption::Latest)]
    version: VersionOption,
    #[builder(default = false)]
    force_mago: bool,
    #[builder(default = FormatterOption::Codesniffer)]
    formatter: FormatterOption,
    #[builder(default = LinterOption::PhpLint)]
    linter: LinterOption,
    #[builder(default = vec![StaticAnalysisOption::Psalm, StaticAnalysisOption::PhpStan])]
    static_analyzers: Vec<StaticAnalysisOption>,
    #[builder(default = RefactorerOption::None)]
    refactorer: RefactorerOption,

    actual_version: OnceCell<String>
}

impl PhpOptions {
    fn using_mago(&self) -> bool {
        if self.force_mago { return true; }
        if self.formatter == FormatterOption::Mago || self.static_analyzers.contains(&StaticAnalysisOption::Mago) {
            return true;
        }
        false
    }
}

// impl Default for PhpOptions {
//     fn default() -> Self {
//         Self {
//             name: "php".to_string(),
//             version: VersionOption::Latest,
//             force_mago: false,
//             formatter: FormatterOption::Codesniffer,
//             linter: LinterOption::PhpLint,
//             static_analyzers: vec![StaticAnalysisOption::Psalm, StaticAnalysisOption::PhpStan],
//             refactorer: RefactorerOption::None,
//         }
//     }
// }

impl LangOptionsTrait for PhpOptions {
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
        if self.force_mago {
            return &FormatterOption::Mago;
        }
        &self.formatter
    }
    fn get_linter(&self) -> &Self::Linter {
        &self.linter
    }
    fn get_refactorer(&self) -> &Self::Refactorer {
        &self.refactorer
    }
    fn get_static_analyzers(&self) -> impl Iterator<Item = &Self::StaticAnalyzer> {
        let mut has_mago = false;
        if self.force_mago {
            has_mago = self.static_analyzers.contains(&StaticAnalysisOption::Mago);
        }
        self.static_analyzers.iter().chain(
            (self.force_mago && !has_mago)
                .then_some(&StaticAnalysisOption::Mago)
                .into_iter(),
        )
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
