use crate::options::Options;

pub mod vcs;

trait GeneratorTrait {
    fn run(&self) -> Result<(), String>;
    fn get_options(&self) -> &Options;
}

trait FileGeneratorTrait {
    fn run(&self, options: &Options) -> Result<(), String>;
}
