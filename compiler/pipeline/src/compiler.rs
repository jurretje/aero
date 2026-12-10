use source::{
    map::{SourceId, SourceMap},
    provider::SourceProvider,
};
use syntax::parsing::parser::Parser;

#[derive(Debug, Clone)]
pub struct CompilerOptions {}

impl Default for CompilerOptions {
    fn default() -> Self {
        Self {}
    }
}

pub struct Compiler {
    pub options: CompilerOptions,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            options: CompilerOptions::default(),
        }
    }

    pub fn compile(
        &mut self,
        provider: impl SourceProvider,
        sources: &mut SourceMap,
        roots: &[SourceId],
    ) -> () {
        let mut parser = Parser::new();

        for root in roots {
            parser.parse(sources, *root);
        }

        todo!()
    }
}
