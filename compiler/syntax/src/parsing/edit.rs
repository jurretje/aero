use source::{location::Location, map::SourceId, span::Span};

use crate::extensions::expression::Symbol;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    Insert(Insertion),
    Delete(Deletion),
    Substitute(Substitution),
}

pub struct SourceEdit {
    edit: Edit,
    source: SourceId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Insertion {
    location: Location,
    symbol: Symbol,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deletion {
    span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Substitution {
    span: Span,
    symbol: Symbol,
}
