pub mod global;
pub mod lang;

use global::{ GlobalOptions};
use lang::{LangOptionsEnum};

pub struct Options {
    global : GlobalOptions,
    language : std::vec::Vec<Box<LangOptionsEnum>>,
}

impl Options {
    pub fn append_lang(&mut self, lang_options: LangOptionsEnum) {
        // TODO: wrap getting
        todo!()
    }

    pub(crate) fn get_global(&self) -> &GlobalOptions {
        &self.global
    }
}
