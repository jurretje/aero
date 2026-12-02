use std::path::{Component, Path, PathBuf};

use source::{loader::SourceResolver, map::SourceMap};

use crate::general::module::{file_system::FileSystemLayout, path::ModulePath};

pub mod file_system;
pub mod path;

#[derive(Debug, Default)]
pub struct ModuleResolver {
    layout: FileSystemLayout,
}

impl ModuleResolver {
    fn find_module(&self, base: &Path, name: &str) -> Result<PathBuf, ()> {
        let name = validate_module_name(name)?;

        let extension = self.layout.extension.trim_start_matches('.');

        let file = base.join(format!("{name}.{extension}"));
        let directory = base
            .join(name)
            .join(format!("{}.{}", self.layout.module_file_name, extension));

        if file.is_file() {
            return Ok(file);
        }

        if directory.is_file() {
            return Ok(directory);
        }

        Err(())
    }

    fn find_child_module(
        &self,
        parent: &Path,
        name: &str,
        parent_is_root: bool,
    ) -> Result<PathBuf, ()> {
        let parent_directory = parent.parent().unwrap_or_else(|| Path::new(""));

        let base = if parent_is_root
            || parent.file_stem() == Some(self.layout.module_file_name.as_ref())
        {
            parent_directory.to_path_buf()
        } else {
            parent_directory.join(parent.file_stem().ok_or(())?)
        };

        self.find_module(&base, name)
    }
}

fn validate_module_name(name: &str) -> Result<&str, ()> {
    let mut components = Path::new(name).components();

    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(name),
        _ => Err(()),
    }
}

impl SourceResolver for ModuleResolver {
    type Location = PathBuf;

    type Path = ModulePath;

    type Error = ();

    fn root_request(&self, name: &str) -> Result<Self::Location, Self::Error> {
        self.find_module(Path::new(""), name)
    }

    fn dependency_request(
        &self,
        sources: &SourceMap,
        path: &Self::Path,
    ) -> Result<Self::Location, Self::Error> {
        let first = path.segments.first().ok_or(())?;

        let (mut location, mut is_root) = sources.source_location(
            first.source,
            |name| {
                self.find_module(Path::new(""), name)
                    .map(|location| (location, true))
            },
            |(parent, parent_is_root), name, _| {
                self.find_child_module(&parent, name, parent_is_root)
                    .map(|location| (location, false))
            },
        )?;

        for segment in &path.segments {
            let name = sources.get_text(*segment);

            location = self.find_child_module(&location, name, is_root)?;

            is_root = false;
        }

        Ok(location)
    }
}
