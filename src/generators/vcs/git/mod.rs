mod git_attributes;

use crate::options::Options;
use crate::generators::GeneratorTrait;


#[cfg(test)]
mod tests;

pub struct GitGenerator<'a> {
    options: &'a Options
}

impl<'a> GeneratorTrait for GitGenerator<'a> {
    fn run(&self) -> Result<(), String> {

        todo!();
    }

    fn get_options(&self) -> &Options {
        &self.options
    }
}
