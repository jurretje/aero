use crate::map::{Region, SourceMap};

pub trait PathView {
    fn segments<'a>(&'a self, sources: &'a SourceMap) -> impl Iterator<Item = &'a str>;
}

#[derive(Debug, Clone)]
pub struct ModulePath {
    segments: Vec<Region>,
}

impl PathView for ModulePath {
    fn segments<'a>(&'a self, sources: &'a SourceMap) -> impl Iterator<Item = &'a str> {
        self.segments.iter().map(|s| sources.text(*s))
    }
}

impl PathView for str {
    fn segments<'a>(&'a self, _: &'a SourceMap) -> impl Iterator<Item = &'a str> {
        self.split('.')
    }
}
