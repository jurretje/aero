use std::path::PathBuf;

use source::{loader::SourceResolver, map::SourceMap};

use crate::general::{module::file_system::FileSystemLayout, path::MPath};

pub mod file_system;

#[derive(Debug, Default)]
pub struct ModuleResolver {
    layout: FileSystemLayout,
}

impl ModuleResolver {}

impl SourceResolver for ModuleResolver {
    type Location = PathBuf;

    type Path = MPath;

    type Error = ();

    fn root_request(&self, name: &str) -> Result<Self::Location, Self::Error> {
        todo!()
    }

    fn dependency_request(
        &self,
        sources: &SourceMap,
        path: &Self::Path,
    ) -> Result<Self::Location, Self::Error> {
        todo!()
    }
}
