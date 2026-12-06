use std::path::{Path, PathBuf};

use crate::{
    map::SourceMap,
    module::{layout::FileSystemLayout, path::ModulePathView},
    provider::SourceProvider,
};

pub mod layout;
pub mod path;

#[derive(Debug)]
pub struct FileSystemSourceProvider {
    pub base: PathBuf,
    pub layout: FileSystemLayout,
}

impl FileSystemSourceProvider {
    pub fn new(value: impl Into<PathBuf>) -> Self {
        Self {
            base: value.into(),
            layout: FileSystemLayout::default(),
        }
    }

    fn module_path(&self, sources: &SourceMap, module: &(impl ModulePathView + ?Sized)) -> PathBuf {
        module
            .segments(sources)
            .fold(PathBuf::new(), |path, segment| path.join(segment))
    }

    fn resolve_module_file(&self, path: &Path) -> Result<PathBuf, FileSystemResolveError> {
        let extension = self.layout.get_extension();
        let module_file_name = self.layout.get_default_module_file_name();

        let file = path.with_extension(extension);
        let directory = path.join(module_file_name).with_extension(extension);

        let file_exists = file.is_file();
        let directory_exists = directory.is_file();

        match (file_exists, directory_exists) {
            (true, true) => Err(FileSystemResolveError::Ambiguous { file, directory }),
            (true, false) => Ok(file),
            (false, true) => Ok(directory),
            (false, false) => Err(FileSystemResolveError::NotFound {
                module: path.to_path_buf(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum FileSystemResolveError {
    NotFound { module: PathBuf },
    Ambiguous { file: PathBuf, directory: PathBuf },
}

impl SourceProvider for FileSystemSourceProvider {
    type Location = PathBuf;
    type ResolveError = FileSystemResolveError;
    type LoadError = std::io::Error;

    fn resolve(
        &self,
        sources: &SourceMap,
        module: &(impl ModulePathView + ?Sized),
    ) -> Result<Self::Location, Self::ResolveError> {
        let path = self.module_path(sources, module);

        self.resolve_module_file(&self.base.join(path))
    }

    fn load(&self, location: &Self::Location) -> Result<String, Self::LoadError> {
        println!("fetching source from {:?}", location);
        std::fs::read_to_string(location)
    }
}
