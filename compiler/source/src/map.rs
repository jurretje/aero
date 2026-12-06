use std::collections::HashMap;

use crate::{
    module::path::ModulePathView,
    provider::{ProvideError, SourceProvider},
    span::Span,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Region {
    pub source: SourceId,
    pub span: Span,
}

#[derive(Debug)]
pub enum SourceName {
    Root(usize),
    Source(Region),
}

#[derive(Debug)]
pub struct Source {
    pub name: SourceName,
    source: String,
}

#[derive(Default, Debug)]
pub struct SourceMap {
    root_names: Vec<String>,
    files: HashMap<SourceId, Source>,
}

impl SourceMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_root<P>(&mut self, provider: &P, name: String) -> Result<SourceId, ProvideError<P>>
    where
        P: SourceProvider,
    {
        let index = self.root_names.len();
        self.root_names.push(name);

        let root_name = self.root_names[index].as_str();

        let source = match self.load(provider, root_name) {
            Ok(source) => source,
            Err(error) => {
                self.root_names.pop();
                return Err(error);
            }
        };

        Ok(self.insert_root(index, source))
    }

    pub fn load_source<P>(
        &mut self,
        provider: &P,
        module: &impl ModulePathView,
        origin: Region,
    ) -> Result<SourceId, ProvideError<P>>
    where
        P: SourceProvider,
    {
        let source = self.load(provider, module)?;

        Ok(self.insert_source(origin, source))
    }

    fn load<'a, P>(
        &self,
        provider: &P,
        module: &'a (impl ModulePathView + ?Sized),
    ) -> Result<String, ProvideError<P>>
    where
        P: SourceProvider,
    {
        let location = provider
            .resolve(self, module)
            .map_err(ProvideError::Resolve)?;

        provider.load(&location).map_err(ProvideError::Load)
    }

    fn insert_root(&mut self, index: usize, source: String) -> SourceId {
        let id = SourceId(self.files.len());
        self.files.insert(
            id,
            Source {
                name: SourceName::Root(index),
                source,
            },
        );

        id
    }

    fn insert_source(&mut self, region: Region, source: String) -> SourceId {
        let id = SourceId(self.files.len());

        self.files.insert(
            id,
            Source {
                name: SourceName::Source(region),
                source,
            },
        );

        id
    }

    pub fn source_location<T, E>(
        &self,
        id: SourceId,
        root: impl FnOnce(&str) -> Result<T, E>,
        mut source: impl FnMut(T, &str, bool) -> Result<T, E>,
    ) -> Result<T, E> {
        fn inner<T, E>(
            this: &SourceMap,
            id: SourceId,
            root: impl FnOnce(&str) -> Result<T, E>,
            source: &mut impl FnMut(T, &str, bool) -> Result<T, E>,
        ) -> Result<T, E> {
            match this.get_file_name(id) {
                SourceName::Root(index) => root(this.get_root_name(*index)),
                SourceName::Source(region) => {
                    let parent = inner(this, region.source, root, source)?;

                    let is_root = matches!(this.get_file_name(region.source), SourceName::Root(_));

                    source(parent, this.get_text(*region), is_root)
                }
            }
        }
        inner(self, id, root, &mut source)
    }

    fn get_root_name(&self, index: usize) -> &str {
        &self.root_names[index]
    }

    pub fn get_file_name(&self, id: SourceId) -> &SourceName {
        &self.files[&id].name
    }

    pub fn get_source(&self, id: SourceId) -> &str {
        &self.files[&id].source
    }

    pub fn get_text(&self, region: Region) -> &str {
        region.span.text(self.get_source(region.source))
    }
}
