use crate::{
    module::path::ModulePathView,
    origin::Ontology,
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

pub type SourceName = Ontology<usize, Region>;

#[derive(Debug)]
pub struct Source {
    pub name: SourceName,
    source: String,
}

#[derive(Default, Debug)]
pub struct SourceMap {
    root_names: Vec<String>,
    sources: Vec<Source>,
}

impl SourceMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_root<P: SourceProvider>(
        &mut self,
        provider: &P,
        name: String,
    ) -> Result<SourceId, ProvideError<P>> {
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

        Ok(self.insert(SourceName::Primitive(index), source))
    }

    pub fn load_source<P: SourceProvider>(
        &mut self,
        provider: &P,
        module: &impl ModulePathView,
        origin: Region,
    ) -> Result<SourceId, ProvideError<P>> {
        let source = self.load(provider, module)?;

        Ok(self.insert(SourceName::Derived(origin), source))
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

    fn insert(&mut self, name: SourceName, source: String) -> SourceId {
        let id = SourceId(self.sources.len());
        self.sources.push(Source { name, source });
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
            match this.file_name(id) {
                SourceName::Primitive(index) => root(this.root_name(*index)),
                SourceName::Derived(region) => {
                    let parent = inner(this, region.source, root, source)?;

                    let is_root =
                        matches!(this.file_name(region.source), SourceName::Primitive(_));

                    source(parent, this.text(*region), is_root)
                }
            }
        }
        inner(self, id, root, &mut source)
    }

    fn root_name(&self, index: usize) -> &str {
        &self.root_names[index]
    }

    fn file_name(&self, id: SourceId) -> &SourceName {
        let SourceId(index) = id;
        &self.sources[index].name
    }

    pub fn source(&self, id: SourceId) -> &str {
        let SourceId(index) = id;
        &self.sources[index].source
    }

    pub fn text(&self, region: Region) -> &str {
        region.span.text(self.source(region.source))
    }
}
