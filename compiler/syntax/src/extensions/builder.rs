use std::collections::HashMap;

use crate::{
    attributes::Annotation,
    extensions::{
        builder::BuildError::UnknownRuleName,
        expression::{Expr, ExprId, Literal, RuleRef, Symbol},
        rule::{Rule, RuleId, RuleName, RuleRegistry},
    },
};

#[derive(Debug)]
pub enum TokenClass {
    Word,
    Delimiter,
}

pub enum ExprBuilder {
    Symbol(Symbol),
    Seq(Vec<ExprBuilder>),
    Alt(Vec<ExprBuilder>),
    Opt(Box<ExprBuilder>),
    Star(Box<ExprBuilder>),
    Plus(Box<ExprBuilder>),
}

pub enum BuildError {
    DuplicateRule(RuleName),
    UnknownRuleName(&'static str),
    UnknownRule(RuleId),
    AlreadyDefined(RuleId),
    MissingDefinition(RuleId),
    WhitespaceUndefined,
}

pub struct RuleBuilder<'a> {
    extension: &'a mut RuleRegistryBuilder,
    annotation: Option<Annotation>,
    id: RuleId,
}

impl RuleBuilder<'_> {
    pub fn annotate(mut self, annotation: Annotation) -> Self {
        self.annotation = Some(annotation);
        self
    }

    pub fn define(
        self,
        build: impl FnOnce(&RuleRegistryBuilder) -> Result<ExprBuilder, BuildError>,
    ) -> Result<RuleId, BuildError> {
        let Self {
            extension,
            annotation,
            id,
        } = self;

        let expression = build(extension)?;

        extension.define_expression(id, annotation, expression)?;

        Ok(id)
    }
}

#[derive(Debug, Default)]
pub struct RuleRegistryBuilder {
    registry: RuleRegistry,
    token_classes: HashMap<RuleId, TokenClass>,
    optional_whitespace: Option<RuleId>,
    required_whitespace: Option<RuleId>,
}

impl RuleRegistryBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn build(self) -> Result<RuleRegistry, BuildError> {
        for &id in self.registry.names.values() {
            if !self.registry.is_defined(id) {
                return Err(BuildError::MissingDefinition(id));
            }
        }

        Ok(self.registry)
    }

    pub fn declare(&mut self, name: &'static str) -> Result<RuleId, BuildError> {
        self.registry
            .declare_rule(RuleName::Bootstrap(name))
            .map_err(BuildError::DuplicateRule)
    }

    pub fn rule(&mut self, id: RuleId) -> RuleBuilder<'_> {
        RuleBuilder {
            extension: self,
            annotation: None,
            id,
        }
    }

    pub fn make_rule(&mut self, name: &'static str) -> Result<RuleBuilder<'_>, BuildError> {
        let id = self.declare(name)?;

        Ok(RuleBuilder {
            extension: self,
            annotation: None,
            id,
        })
    }

    pub fn token(
        &mut self,
        name: &'static str,
        class: TokenClass,
        value: &'static str,
    ) -> Result<RuleId, BuildError> {
        let id = self.declare(name)?;
        self.token_classes.insert(id, class);

        self.define_expression(id, None, self.string(value))?;
        Ok(id)
    }

    fn define_expression(
        &mut self,
        id: RuleId,
        annotation: Option<Annotation>,
        expression: ExprBuilder,
    ) -> Result<(), BuildError> {
        if !self.registry.is_declared(id) {
            return Err(BuildError::UnknownRule(id));
        }

        if self.registry.is_defined(id) {
            return Err(BuildError::AlreadyDefined(id));
        }

        let expression = self.compile(expression);

        self.registry
            .define_rule(
                id,
                Rule {
                    expression,
                    annotation,
                },
            )
            .map_err(BuildError::UnknownRule)?;

        Ok(())
    }

    pub fn define_whitespace(&mut self) -> Result<(), BuildError> {
        let whitespace = self.make_rule("whitespace")?.define(|r| {
            Ok(r.alt([
                r.literal(' '),
                r.literal('\t'),
                r.literal('\n'),
                r.literal('\r'),
            ]))
        })?;

        self.optional_whitespace = Some(
            self.make_rule("optional_whitespace")?
                .define(|r| Ok(r.star(r.ref_rule(whitespace))))?,
        );

        self.required_whitespace = Some(
            self.make_rule("required_whitespace")?
                .define(|r| Ok(r.plus(r.ref_rule(whitespace))))?,
        );

        Ok(())
    }

    fn whitespace_between(&self, left: RuleId, right: RuleId) -> Option<ExprBuilder> {
        let left_class = self.token_classes.get(&left)?;
        let right_class = self.token_classes.get(&right)?;

        let whitespace = match (left_class, right_class) {
            (TokenClass::Word, TokenClass::Word) => self.required_whitespace?,
            _ => self.optional_whitespace?,
        };

        Some(self.ref_rule(whitespace))
    }
}

impl RuleRegistryBuilder {
    pub fn ref_rule(&self, rule: RuleId) -> ExprBuilder {
        ExprBuilder::Symbol(Symbol::Construct(RuleRef::Local(rule)))
    }

    pub fn ref_builtin(&self, name: &'static str) -> Result<ExprBuilder, BuildError> {
        let id = self
            .registry
            .names
            .get(&RuleName::Bootstrap(name))
            .copied()
            .ok_or(UnknownRuleName(name))?;
        Ok(self.ref_rule(id))
    }

    pub fn string(&self, value: &'static str) -> ExprBuilder {
        ExprBuilder::Seq(
            value
                .chars()
                .map(|c| ExprBuilder::Symbol(Symbol::Literal(Literal::Bootstrap(c))))
                .collect(),
        )
    }

    pub fn literal(&self, c: char) -> ExprBuilder {
        ExprBuilder::Symbol(Symbol::Literal(Literal::Bootstrap(c)))
    }

    pub fn alt(&self, exprs: impl IntoIterator<Item = ExprBuilder>) -> ExprBuilder {
        ExprBuilder::Alt(exprs.into_iter().collect())
    }

    pub fn seq(&self, exprs: impl IntoIterator<Item = ExprBuilder>) -> ExprBuilder {
        ExprBuilder::Seq(exprs.into_iter().collect())
    }

    pub fn opt(&self, expr: ExprBuilder) -> ExprBuilder {
        ExprBuilder::Opt(Box::new(expr))
    }

    pub fn star(&self, expr: ExprBuilder) -> ExprBuilder {
        ExprBuilder::Star(Box::new(expr))
    }

    pub fn plus(&self, expr: ExprBuilder) -> ExprBuilder {
        ExprBuilder::Plus(Box::new(expr))
    }

    fn compile_seq(&mut self, items: Vec<ExprBuilder>) -> ExprId {
        let mut compiled = Vec::new();
        let mut previous = None;

        for item in items {
            if let Some(current) = self.token_id(&item) {
                if let Some(previous) = previous {
                    if let Some(whitespace) = self.whitespace_between(previous, current) {
                        compiled.push(self.compile(whitespace));
                    }
                }

                previous = Some(current);
            } else {
                previous = None;
            }
            compiled.push(self.compile(item));
        }

        self.registry.add_expression(Expr::Seq(compiled))
    }

    fn token_id(&self, expr: &ExprBuilder) -> Option<RuleId> {
        match expr {
            ExprBuilder::Symbol(Symbol::Construct(RuleRef::Local(id))) => {
                self.token_classes.contains_key(id).then_some(*id)
            }
            _ => None,
        }
    }

    pub fn compile(&mut self, builder: ExprBuilder) -> ExprId {
        let expression = match builder {
            ExprBuilder::Seq(items) => {
                return self.compile_seq(items);
            }
            ExprBuilder::Alt(items) => {
                Expr::Alt(items.into_iter().map(|item| self.compile(item)).collect())
            }
            ExprBuilder::Opt(item) => Expr::Opt(self.compile(*item)),
            ExprBuilder::Star(item) => Expr::Star(self.compile(*item)),
            ExprBuilder::Plus(item) => Expr::Plus(self.compile(*item)),
            ExprBuilder::Symbol(symbol) => Expr::Symbol(symbol),
        };

        self.registry.add_expression(expression)
    }
}
