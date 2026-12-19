use source::map::SourceMap;

use crate::diagnostic::Diagnostic;

pub struct RenderConfig {}

pub struct Renderer<'a> {
    sources: &'a SourceMap,
    config: RenderConfig,
}

impl Renderer<'_> {
    pub fn render(&self, diagnostic: &Diagnostic) -> Result<(), ()> {
        todo!()
    }
}
