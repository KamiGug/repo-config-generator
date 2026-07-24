#[cfg(test)]
mod tests;
use std::path::{Path, PathBuf};

use bon::Builder;

#[derive(Debug, PartialEq)]
pub enum SystemLevelManagerOption {
    Nix,
    // Mise,
    // Vagrant,
    // DevContainer,
    // Pkgx,
    // Proto,
    None
}

#[derive(Debug, PartialEq)]
pub enum RunnerOption {
    Taskfile,
    // Justfile,
    // Bash,
    None
}

#[derive(Debug, PartialEq)]
pub enum HookManagerOption {
    Lefthook,
    // Precommit,
    // Bash,
    None
}

#[derive(Debug, PartialEq)]
pub enum SpellCheckerOption {
    Typos,
    // Harper,
    None
}

#[derive(Debug, PartialEq)]
pub enum ForceVcsOption {
    Force,
    Preclude,
    None
}

#[derive(Debug, PartialEq)]
pub enum VcsOption {
    Git,
    // Jj,
    None,
}

#[derive(Debug, PartialEq)]
pub enum CollisionOption {
    AppendSuffix(String),
    ForceRemove,
}

#[derive(Debug, PartialEq,PartialOrd)]
pub enum VerbosityOption {
    None,
    Quiet,
    Normal,
    Verbose,
    Debug
}

#[derive(Debug, PartialEq)]
pub enum SecretManagerOption {
    Sops,
    // Sopsage,
    // Rops,
    // GitSecret // https://sobolevn.me/git-secret/
    None
}


#[derive(Debug, PartialEq)]
pub enum CiOption {
    // Gitlab,
    // Github,
    Forgejo,
    // Gitea,
    // Awx,
    // Jenkins,
    // Woodpecker,
    None
}

#[derive(Builder)]
pub struct GlobalOptions {
    project_name: String,
    project_desc: String,
    #[builder(default = PathBuf::from("."))]
    path: PathBuf,
    // TODO: consider making a vector - if so add direnv stategy selection
    #[builder(default = SystemLevelManagerOption::Nix)]
    system_level_manager: SystemLevelManagerOption,
    #[builder(default = RunnerOption::Taskfile)]
    runner: RunnerOption,
    #[builder(default = HookManagerOption::Lefthook)]
    hook_manager: HookManagerOption,
    #[builder(default = SpellCheckerOption::Typos)]
    spell_checker: SpellCheckerOption,
    #[builder(default = ForceVcsOption::None)]
    force_vcs: ForceVcsOption,
    #[builder(default = VcsOption::Git)]
    vcs: VcsOption,
    #[builder(default = SecretManagerOption::None)]
    secret_manager: SecretManagerOption,
    #[builder(default = CiOption::None)]
    ci: CiOption,
    #[builder(default = CollisionOption::AppendSuffix(".old".to_string()))]
    collision_option: CollisionOption,
    #[builder(default = VerbosityOption::Normal)]
    verbosity: VerbosityOption,
    #[builder(default = true)]
    allow_broken_wips: bool,
}

impl GlobalOptions {
    pub fn get_project_name(&self) -> &str {
        &self.project_name
    }
    pub fn get_project_desc(&self) -> &str {
        &self.project_desc
    }
    pub fn get_path(&self) -> &Path {
        &self.path
    }
    pub fn get_system_level_manager(&self) -> &SystemLevelManagerOption {
        &self.system_level_manager
    }
    pub fn get_verbosity(&self) -> &VerbosityOption {
        &self.verbosity
    }
}

// impl Default for GlobalOptions {
    // fn default() -> Self {
    //     Self {
    //         project_name: "Sample App".to_string(),
    //         project_desc: "Sample App Description".to_string(),
    //         system_level_manager: SystemLevelManagerOption::Nix,
    //         runner: RunnerOption::Taskfile,
    //         hook_manager: HookManagerOption::Lefthook,
    //         spell_checker: SpellCheckerOption::Typos,
    //         force_vcs: ForceVcsOption::None,
    //         vcs: VcsOption::Git,
    //         secret_manager: SecretManagerOption::None,
    //         collision_option: CollisionOption::AppendSuffix(".old".to_string()),
    //         verbosity: VerbosityOption::Normal,
    //         allow_broken_wips: true,
    //     }
    // }
// }
