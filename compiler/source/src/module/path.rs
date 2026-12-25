use crate::map::{Region, SourceMap};

pub trait PathView {
    fn segments<'a>(&'a self, sources: &'a SourceMap) -> impl Iterator<Item = &'a str>;
}

impl PathView for str {
    fn segments<'a>(&'a self, _: &'a SourceMap) -> impl Iterator<Item = &'a str> {
        self.split('.')
    }
}
