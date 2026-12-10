use crate::{attributes::Annotation, extensions::expression::ExprId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuleId(pub usize);

#[derive(Debug, Clone)]
pub struct Rule {
    pub expression: ExprId,
    pub annotation: Option<Annotation>,
}
