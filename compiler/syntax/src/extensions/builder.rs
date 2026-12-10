use std::collections::HashMap;

use source::origin::Trace;

use crate::{
    attributes::Annotation,
    extensions::{
        SyntaxExtension,
        expression::{Expr, ExprId, Literal, RuleName, RuleRef},
        registry::RuleRegistry,
        rule::{Rule, RuleId},
    },
};

pub enum TokenClass {
    Word,
    Delimiter,
}

pub enum ExprBuilder {
    Symbol(Trace<Literal, RuleRef>),
    Seq(Vec<ExprBuilder>),
    Alt(Vec<ExprBuilder>),
    Opt(Box<ExprBuilder>),
    Star(Box<ExprBuilder>),
    Plus(Box<ExprBuilder>),
}

pub enum BuildError {
    DuplicateRule(RuleName),
    UnknownRule(RuleId),
    AlreadyDefined(RuleId),
    MissingDefinition(RuleId),
}

pub struct RuleBuilder<'a> {
    extension: &'a mut ExtensionBuilder,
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
        build: impl FnOnce(&ExtensionBuilder) -> Result<ExprBuilder, BuildError>,
    ) -> Result<RuleId, BuildError> {
        let Self {
            extension,
            annotation,
            id,
        } = self;

        let expression = build(extension)?;

        extension.define_expression(id, annotation, expression)?;

        Ok(self.id)
    }
}

pub struct ExtensionBuilder {
    registry: RuleRegistry,
    token_classes: HashMap<RuleId, TokenClass>,
    optional_whitespace: Option<RuleId>,
    required_whitespace: Option<RuleId>,
}

impl ExtensionBuilder {
    pub fn new() -> Self {
        Self {
            registry: RuleRegistry::default(),
            token_classes: HashMap::new(),
            optional_whitespace: None,
            required_whitespace: None,
        }
    }

    pub fn build(self) -> Result<SyntaxExtension, BuildError> {
        // TODO
        Ok(SyntaxExtension(self.registry))
    }

    pub fn declare(&mut self, name: &'static str) -> Result<RuleId, BuildError> {
        self.registry
            .declare_rule(RuleName::Fundamental(name))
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

impl ExtensionBuilder {
    pub fn ref_rule(&self, rule: RuleId) -> ExprBuilder {
        ExprBuilder::Symbol(Trace::Derived(RuleRef::Local(rule)))
    }

    pub fn ref_builtin(&self, name: &'static str) -> Result<ExprBuilder, BuildError> {
        let id = self
            .registry
            .rule_id(&RuleName::Fundamental(name))
            .ok_or_else(|| todo!())?;
        Ok(self.ref_rule(id))
    }

    pub fn string(&self, s: &'static str) -> ExprBuilder {
        ExprBuilder::Seq(
            s.chars()
                .map(|c| ExprBuilder::Symbol(Trace::Fundamental(Literal::Fundamental(c))))
                .collect(),
        )
    }

    pub fn literal(&self, c: char) -> ExprBuilder {
        ExprBuilder::Symbol(Trace::Fundamental(Literal::Fundamental(c)))
    }

    pub fn alt(&self, expressions: impl IntoIterator<Item = ExprBuilder>) -> ExprBuilder {
        ExprBuilder::Alt(expressions.into_iter().collect())
    }

    pub fn seq(&self, expressions: impl IntoIterator<Item = ExprBuilder>) -> ExprBuilder {
        ExprBuilder::Seq(expressions.into_iter().collect())
    }

    pub fn opt(&self, expression: ExprBuilder) -> ExprBuilder {
        ExprBuilder::Opt(Box::new(expression))
    }

    pub fn star(&self, expression: ExprBuilder) -> ExprBuilder {
        ExprBuilder::Star(Box::new(expression))
    }

    pub fn plus(&self, expression: ExprBuilder) -> ExprBuilder {
        ExprBuilder::Plus(Box::new(expression))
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

    fn token_id(&self, expression: &ExprBuilder) -> Option<RuleId> {
        match expression {
            ExprBuilder::Symbol(Trace::Derived(RuleRef::Local(id))) => {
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
