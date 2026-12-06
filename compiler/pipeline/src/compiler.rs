use serde::{Deserialize, Serialize};
use source::{
    provider::SourceProvider,
    map::{SourceId, SourceMap},
};
use syntax::{parser::ParseCosts, theme::ThemeName};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilerOptions {
    pub parse_costs: ParseCosts,
    pub theme: ThemeName,
}

impl Default for CompilerOptions {
    fn default() -> Self {
        Self {
            parse_costs: ParseCosts {
                insert: 2,
                delete: 4,
                replace: 5,
            },
            theme: ThemeName::Feather,
        }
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
        ()
    }
}
