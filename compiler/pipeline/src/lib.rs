use serde::{Deserialize, Serialize};
use source::{
    map::{SourceId, SourceMap},
    span::Span,
};
use syntax::{
    grammar::build_grammar,
    graph::{GrammarGraph, GrammarGraphBuilder},
    lexer::Lexer,
    node::Node,
    parser::{ParseCosts, build_ast, parse},
    theme::{Style, ThemeName},
    token::TokenKind,
};

pub mod diagnostics;
pub mod lowering;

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

#[derive(Debug, Serialize)]
pub struct StylizedToken {
    kind: TokenKind,
    span: Span,
    style: Style,
}

#[derive(Debug, Serialize)]
pub struct Analysis {
    pub tokens: Vec<StylizedToken>,
    pub parsed: Option<Node>,
}

pub struct CompileOutput {}

pub struct Compiler {
    pub options: CompilerOptions,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            options: CompilerOptions::default(),
        }
    }

    pub fn compile(&mut self, sources: &mut SourceMap, roots: &[SourceId]) -> CompileOutput {
        CompileOutput {}
    }
}
