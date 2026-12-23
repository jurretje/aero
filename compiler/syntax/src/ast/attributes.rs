use std::collections::HashMap;

use source::{ModulePath, Region};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttributeId(pub usize);

pub struct Attribute {
    module: ModulePath,
    region: Region,
}

pub struct AttributeRegistry {
    pub definitions: HashMap<AttributeId, Attribute>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Annotation {
    Attribute,
    ModulePath,
    Identifier,
    Ind,
    Const,
    Expr,
    Lambda,
    Forall,
}

pub struct AttributeResolver {}
