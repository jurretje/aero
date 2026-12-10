use std::collections::HashMap;

use source::{map::Region, module::path::ModulePath};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttributeId(pub usize);

pub struct Attribute {
    module: ModulePath,
    region: Region,
}

pub struct AttributeRegistry {
    pub definitions: HashMap<AttributeId, Attribute>,
}

#[derive(Debug, Clone)]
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
