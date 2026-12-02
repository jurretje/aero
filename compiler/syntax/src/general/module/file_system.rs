use std::path::PathBuf;

use source::loader::SourceProvider;

pub struct SystemFileProvider {
    pub base: PathBuf,
}

impl SourceProvider for SystemFileProvider {
    type Location = PathBuf;
    type Error = std::io::Error;

    fn load(&mut self, request: &Self::Location) -> Result<String, Self::Error> {
        std::fs::read_to_string(self.base.join(request))
    }
}

#[derive(Debug)]
pub struct FileSystemLayout {
    pub extension: &'static str,
    pub module_file_name: &'static str,
}

impl Default for FileSystemLayout {
    fn default() -> Self {
        Self {
            extension: "ae",
            module_file_name: "mod",
        }
    }
}
