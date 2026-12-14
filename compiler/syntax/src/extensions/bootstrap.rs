use crate::{
    attributes::Annotation,
    extensions::{
        builder::{BuildError, RuleRegistryBuilder, TokenClass},
        rule::{RuleId, RuleRegistry},
    },
};

pub fn bootstrap() -> Result<(RuleRegistry, RuleId), BuildError> {
    let mut b = RuleRegistryBuilder::new();
    b.define_whitespace()?;

    define_lexical(&mut b)?;
    define_tokens(&mut b)?;

    // MODULE_PATH := IDENT ("::" IDENT)*
    let module_path = b
        .make_rule("module_path")?
        .annotate(Annotation::ModulePath)
        .define(|r| {
            Ok(r.seq([
                r.ref_builtin("token_ident")?,
                r.star(r.seq([
                    r.ref_builtin("delimiter_square")?,
                    r.ref_builtin("token_ident")?,
                ])),
            ]))
        })?;

    // MODULE := "mod" MODULE_PATH
    let module = b.make_rule("mod")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("keyword_mod")?,
            r.ref_builtin("required_whitespace")?,
            r.ref_rule(module_path),
        ]))
    })?;

    // ATTRIBUTE := "#[" MODULE_PATH "]"
    let attribute = b.make_rule("attribute")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("delimiter_hash")?,
            r.ref_builtin("delimiter_open_bracket")?,
            r.ref_rule(module_path),
            r.ref_builtin("delimiter_close_bracket")?,
        ]))
    })?;

    // ATTRIBUTES := ATTRIBUTE*
    let attributes = b
        .make_rule("attributes")?
        .define(|r| Ok(r.star(r.ref_rule(attribute))))?;

    // QUALIFIED_IDENT := MODULE_PATH "." IDENT
    let qualified_ident = b.make_rule("qualified_ident")?.define(|r| {
        Ok(r.seq([
            r.ref_rule(module_path),
            r.ref_builtin("delimiter_dot")?,
            r.ref_builtin("token_ident")?,
        ]))
    })?;

    let expr = b.declare("expr")?;

    // PAREN_EXPR := "(" EXPR ")"
    let paren_expr = b.make_rule("paren_expr")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("delimiter_open_paren")?,
            r.ref_rule(expr),
            r.ref_builtin("delimiter_close_paren")?,
        ]))
    })?;

    // TYPE_SPEC := ":" EXPR
    let type_spec = b
        .make_rule("type_spec")?
        .define(|r| Ok(r.seq([r.ref_builtin("delimiter_colon")?, r.ref_rule(expr)])))?;

    // BINDER_GROUP := IDENT+ TYPE_SPEC
    let binder_group = b
        .make_rule("binder_group")?
        .define(|r| Ok(r.seq([r.plus(r.ref_builtin("token_ident")?), r.ref_rule(type_spec)])))?;

    // EXPLICIT_SECTION := "(" BINDER_GROUP ")"
    let explicit_section = b.make_rule("explicit_section")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("delimiter_open_paren")?,
            r.ref_rule(binder_group),
            r.ref_builtin("delimiter_close_paren")?,
        ]))
    })?;

    // IMPLICIT_SECTION := "{" BINDER_GROUP "}"
    let implicit_section = b.make_rule("implicit_section")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("delimiter_open_brace")?,
            r.ref_rule(binder_group),
            r.ref_builtin("delimiter_close_brace")?,
        ]))
    })?;

    // PARAMS := (EXPLICIT_SECTION | IMPLICIT_SECTION)*
    let params = b.make_rule("params")?.define(|r| {
        Ok(r.star(r.alt([r.ref_rule(explicit_section), r.ref_rule(implicit_section)])))
    })?;

    // LAMBDA := "fn" PARAMS TYPE_SPEC? "=>" EXPR
    let lambda = b.make_rule("lambda")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("keyword_fn")?,
            r.ref_rule(params),
            r.opt(r.ref_rule(type_spec)),
            r.ref_builtin("delimiter_fat_arrow")?,
            r.ref_rule(expr),
        ]))
    })?;

    // FORALL := "forall" PARAMS TYPE_SPEC? "," EXPR
    let forall = b.make_rule("forall")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("keyword_forall")?,
            r.ref_rule(params),
            r.opt(r.ref_rule(type_spec)),
            r.ref_builtin("delimiter_comma")?,
            r.ref_rule(expr),
        ]))
    })?;

    let universe_level = b.declare("universe_level")?;

    // PAREN_LEVEL := "(" UNIVERSE_LEVEL ")"
    let paren_level = b.make_rule("paren_level")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("delimiter_open_paren")?,
            r.ref_rule(universe_level),
            r.ref_builtin("delimiter_close_paren")?,
        ]))
    })?;

    // UNIVERSE_LEVEL := IDENT | "zero" | "succ" UNIVERSE_LEVEL | "max" UNIVERSE_LEVEL UNIVERSE_LEVEL | "(" UNIVERSE_LEVEL ")"
    b.rule(universe_level).define(|r| {
        Ok(r.alt([
            r.ref_builtin("token_ident")?,
            r.ref_builtin("keyword_zero")?,
            r.seq([r.ref_builtin("keyword_succ")?, r.ref_rule(universe_level)]),
            r.seq([
                r.ref_builtin("keyword_max")?,
                r.ref_rule(universe_level),
                r.ref_rule(universe_level),
            ]),
            r.ref_rule(paren_level),
        ]))
    })?;

    // SORT_EXPR := "Sort" UNIVERSE_LEVEL?
    let sort_expr = b.make_rule("sort_expr")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("keyword_sort")?,
            r.opt(r.ref_rule(universe_level)),
        ]))
    })?;

    // ATOMIC_EXPR := IDENT | SORT_EXPR | PAREN_EXPR | LAMBDA | FORALL
    let atomic_expr = b.make_rule("atomic_expr")?.define(|r| {
        Ok(r.alt([
            r.ref_builtin("token_ident")?,
            r.ref_rule(sort_expr),
            r.ref_rule(paren_expr),
            r.ref_rule(lambda),
            r.ref_rule(forall),
        ]))
    })?;

    // APP_EXPR := ATOMIC_EXPR ATOMIC_EXPR*
    let app_expr = b
        .make_rule("app_expr")?
        .define(|r| Ok(r.seq([r.ref_rule(atomic_expr), r.star(r.ref_rule(atomic_expr))])))?;

    // EXPR := APP_EXPR ("->" EXPR)?
    b.rule(expr).define(|r| {
        Ok(r.seq([
            r.ref_rule(app_expr),
            r.opt(r.seq([r.ref_builtin("delimiter_arrow")?, r.ref_rule(expr)])),
        ]))
    })?;

    // CONST := "def" QUALIFIED_IDENT PARAMS TYPE_SPEC ":=" EXPR
    let constant = b.make_rule("constant")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("keyword_def")?,
            r.ref_builtin("required_whitespace")?,
            r.ref_rule(qualified_ident),
            r.ref_rule(params),
            r.ref_rule(type_spec),
            r.ref_builtin("delimiter_assign")?,
            r.ref_rule(expr),
        ]))
    })?;

    // CONSTRUCTOR := "|" IDENT PARAMS TYPE_SPEC
    let constructor = b.make_rule("constructor")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("delimiter_pipe")?,
            r.ref_builtin("token_ident")?,
            r.ref_rule(params),
            r.ref_rule(type_spec),
        ]))
    })?;

    // IND := "ind" QUALIFIED_IDENT PARAMS TYPE_SPEC ":=" CONSTRUCTOR* "elim" IDENT
    let ind = b.make_rule("ind")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("keyword_ind")?,
            r.ref_rule(qualified_ident),
            r.ref_rule(params),
            r.ref_rule(type_spec),
            r.ref_builtin("delimiter_assign")?,
            r.star(r.ref_rule(constructor)),
            r.ref_builtin("keyword_elim")?,
            r.ref_builtin("token_ident")?,
        ]))
    })?;

    let declaration = b.make_rule("declaration")?.define(|r| {
        Ok(r.seq([
            r.ref_rule(attributes),
            r.alt([r.ref_rule(module), r.ref_rule(ind), r.ref_rule(constant)]),
        ]))
    })?;

    // ENV := (MODULE | IND | CONST)*
    let environment = b
        .make_rule("env")?
        .define(|r| Ok(r.star(r.ref_rule(declaration))))?;

    b.build().map(|r| (r, environment))
}

fn define_lexical(b: &mut RuleRegistryBuilder) -> Result<(), BuildError> {
    let alphabetic = b
        .make_rule("alphabetic")?
        .define(|r| Ok(r.alt(('a'..='z').map(|c| r.literal(c)))))?;

    b.make_rule("token_ident")?.define(|r| {
        Ok(r.seq([
            r.ref_builtin("optional_whitespace")?,
            r.plus(r.alt([r.ref_rule(alphabetic), r.literal('_')])),
        ]))
    })?;

    Ok(())
}

fn define_tokens(b: &mut RuleRegistryBuilder) -> Result<(), BuildError> {
    const DELIMITERS: [(&str, &str); 16] = [
        ("delimiter_pipe", "|"),
        ("delimiter_colon", ":"),
        ("delimiter_comma", ","),
        ("delimiter_dot", "."),
        ("delimiter_placeholder", "_"),
        ("delimiter_open_paren", "("),
        ("delimiter_close_paren", ")"),
        ("delimiter_open_brace", "{"),
        ("delimiter_close_brace", "}"),
        ("delimiter_open_bracket", "["),
        ("delimiter_close_bracket", "]"),
        ("delimiter_hash", "#"),
        ("delimiter_assign", ":="),
        ("delimiter_arrow", "->"),
        ("delimiter_fat_arrow", "=>"),
        ("delimiter_square", "::"),
    ];

    const KEYWORDS: [(&str, &str); 12] = [
        ("keyword_fn", "fn"),
        ("keyword_forall", "forall"),
        ("keyword_mod", "mod"),
        ("keyword_ind", "ind"),
        ("keyword_def", "def"),
        ("keyword_elim", "elim"),
        ("keyword_self", "Self"),
        ("keyword_prop", "Prop"),
        ("keyword_sort", "Sort"),
        ("keyword_max", "max"),
        ("keyword_succ", "succ"),
        ("keyword_zero", "zero"),
    ];

    for (name, literal) in DELIMITERS {
        b.token(name, TokenClass::Delimiter, literal)?;
    }

    for (name, literal) in KEYWORDS {
        b.token(name, TokenClass::Word, literal)?;
    }

    Ok(())
}
