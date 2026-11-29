use std::path::PathBuf;

use source::{loader::SourceResolver, map::SourceMap};

use crate::general::path::MPath;

pub struct ModuleResolver {}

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
