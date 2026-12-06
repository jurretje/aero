use crate::{
    map::{SourceMap, SourceName},
    module::path::ModulePathView,
};

#[derive(Debug)]
pub enum ProvideError<P: SourceProvider> {
    Resolve(P::ResolveError),
    Load(P::LoadError),
}

pub trait SourceProvider {
    type Location;
    type ResolveError;
    type LoadError;

    fn resolve(
        &self,
        sources: &SourceMap,
        module: &(impl ModulePathView + ?Sized),
    ) -> Result<Self::Location, Self::ResolveError>;

    fn load(&self, location: &Self::Location) -> Result<String, Self::LoadError>;
}
