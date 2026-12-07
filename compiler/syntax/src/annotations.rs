use std::collections::HashMap;

use source::{module::path::ModulePath, origin::Origin};

pub type Annotation = Origin<BuiltinAnnotation, ModulePath>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnnotationId(pub usize);

pub struct AnnotationRegistry {
    pub definitions: HashMap<AnnotationId, Annotation>,
}

#[derive(Debug, Clone)]
pub enum BuiltinAnnotation {}
