use std::path::Path;

use crate::options::Options;

struct FileSystemService<'a> {
    pub options: &'a Options
}

impl<'a> FileSystemService<'a> {

    fn backup(&self, path: &Path) -> Result<(), String>
    {
        println!("{:?}", path);
        todo!()
    }
}
