use serde::Serialize;
use source::span::Span;
use syntax::{node::Node, theme::Style, token::TokenKind};

pub mod compiler;
pub mod diagnostics;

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
