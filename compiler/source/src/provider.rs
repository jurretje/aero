use crate::{PathView, SourceMap};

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
        module: &(impl PathView + ?Sized),
    ) -> Result<Self::Location, Self::ResolveError>;

    fn load(&self, location: &Self::Location) -> Result<String, Self::LoadError>;
}
