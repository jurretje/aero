use source::{location::Location, map::SourceId, span::Span};

use crate::extensions::expression::Symbol;

pub enum Edit {
    Insert(Insertion),
    Delete(Deletion),
    Substitute(Substitution),
}

pub struct SourceEdit {
    edit: Edit,
    source: SourceId,
}

pub struct Insertion {
    location: Location,
    symbol: Symbol,
}

pub struct Deletion {
    span: Span,
}

pub struct Substitution {
    span: Span,
    symbol: Symbol,
}
