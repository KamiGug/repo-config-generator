use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::options::Options;
use crate::options::global::VerbosityOption;

pub struct Logger<'a> {
    pub options: &'a Options,
    start_times: HashMap<String, u128>,

}

impl<'a> Logger<'a> {
    pub fn log(&self, message: &str, level: &VerbosityOption) {
        if level >= self.options.get_global().get_verbosity() {
            println!("{}", message.to_owned());
        }
    }

    pub fn start(&mut self, name: &str, message: &str, level: &VerbosityOption) {
        let timestamp : u128 = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis();
        self.start_times.insert(name.to_owned(), timestamp);
        let msg = format!("[{0}]: {1}", name, message);
        self.log(&msg, level);
    }

    pub fn end(&self, name: &str, message: &str, level: &VerbosityOption) {


        let msg = format!("[{0}]: {1}", name, message);
        self.log(&msg, level);
    }
}

#[cfg(test)]
mod tests {

}
