#[derive(Debug)]
pub struct FileSystemLayout {
    extension: &'static str,
    module_file_name: &'static str,
}

impl FileSystemLayout {
    pub fn get_extension(&self) -> &str {
        self.extension.trim_start_matches(".")
    }

    pub fn get_default_module_file_name(&self) -> &str {
        self.module_file_name
    }
}

impl Default for FileSystemLayout {
    fn default() -> Self {
        Self {
            extension: "ae",
            module_file_name: "mod",
        }
    }
}
