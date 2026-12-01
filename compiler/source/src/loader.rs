use crate::{
    map::{SourceId, SourceMap},
    span::Span,
};

pub trait SourceResolver {
    type Location;
    type Path;
    type Error;

    fn root_request(&self, name: &str) -> Result<Self::Location, Self::Error>;

    fn dependency_request(
        &self,
        sources: &SourceMap,
        path: &Self::Path,
    ) -> Result<Self::Location, Self::Error>;
}

pub trait SourceProvider {
    type Location;
    type Error;

    fn load(&mut self, request: &Self::Location) -> Result<String, Self::Error>;
}

#[derive(Debug)]
pub enum LoadError<ResolveError, ProviderError> {
    Resolve(ResolveError),
    Provider(ProviderError),
}

pub struct SourceLoader<P, R> {
    pub provider: P,
    pub resolver: R,
}

impl<P, R> SourceLoader<P, R>
where
    P: SourceProvider,
    R: SourceResolver<Location = P::Location>,
{
    pub fn load_root(
        &mut self,
        sources: &mut SourceMap,
        name: &str,
    ) -> Result<SourceId, LoadError<R::Error, P::Error>> {
        let location = self
            .resolver
            .root_request(name)
            .map_err(LoadError::Resolve)?;
        let source = self.provider.load(&location).map_err(LoadError::Provider)?;

        Ok(sources.insert_root(name.to_string(), source))
    }

    pub fn load_dependency(
        &mut self,
        sources: &mut SourceMap,
        parent: SourceId,
        path: &R::Path,
        span: Span,
    ) -> Result<SourceId, LoadError<R::Error, P::Error>> {
        let location = self
            .resolver
            .dependency_request(sources, path)
            .map_err(LoadError::Resolve)?;

        let source = self.provider.load(&location).map_err(LoadError::Provider)?;

        Ok(sources.insert_source(parent, span, source))
    }
}
