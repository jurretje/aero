use std::collections::HashMap;

use source::Region;

use crate::resolvers::module_path::ModulePath;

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
    Module,
    ModulePath,
    Inductive,
    Ident,
    QualifiedIdent,
    BinderGroup,
    ExplicitBinder,
    ImplicitBinder,
    SelfType,
    Const,
    Expr,
    Lambda,
    Pi,
    Prop,
    Sort,
    LevelIdent,
    LevelZero,
    LevelSucc,
    LevelMax,
}

pub struct AttributeResolver {}
