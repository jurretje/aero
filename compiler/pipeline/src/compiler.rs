use source::{
    map::{SourceId, SourceMap},
    provider::SourceProvider,
};
use syntax::parsing::parser::Parser;

#[derive(Debug, Clone)]
pub struct CompilerConfig {}

impl Default for CompilerConfig {
    fn default() -> Self {
        Self {}
    }
}

pub struct Compiler {
    pub config: CompilerConfig,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            config: CompilerConfig::default(),
        }
    }

    pub fn compile(
        &mut self,
        provider: impl SourceProvider,
        sources: &mut SourceMap,
        roots: &[SourceId],
    ) -> Result<(), ()> {
        let mut parser = Parser::new().map_err(|_| ())?;

        for root in roots {
            parser.parse(&provider, sources, *root);
        }

        todo!()
    }
}
