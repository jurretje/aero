use crate::map::{Region, SourceMap};

pub trait ModulePathView {
    fn segments<'a>(&'a self, sources: &'a SourceMap) -> impl Iterator<Item = &'a str>;
}

#[derive(Debug, Clone)]
pub struct ModulePath {
    segments: Vec<Region>,
}

impl ModulePathView for ModulePath {
    fn segments<'a>(&'a self, sources: &'a SourceMap) -> impl Iterator<Item = &'a str> {
        self.segments.iter().map(|s| sources.get_text(*s))
    }
}

impl ModulePathView for str {
    fn segments<'a>(&'a self, _: &'a SourceMap) -> impl Iterator<Item = &'a str> {
        self.split('.')
    }
}
