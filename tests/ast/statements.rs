use eecee::ast::*;
use eecee::indent_printer::IndentContext;
use internment::Intern;
use rpds::{VectorSync, vector_sync};

#[test]
fn test_stmt_display_expr() {
    let expr = Expression::Any(Intern::new("x".to_string()));
    let stmt = Statement::Expression(expr);
    assert_eq!(format!("{}", stmt), "x;\n");
}

#[test]
fn test_stmt_display_compound_with_declare_no_init() {
    let stmt = Statement::Compound(
        CompoundStatement::builder()
            .declarations(vector_sync![Declaration::Declaration {
                specifiers: SpecifierList::builder()
                    .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                    .build(),
                declarators: vector_sync![
                    InitDeclarator::builder()
                        .declarator(
                            Declarator::builder()
                                .pointer(None)
                                .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                    "a".parse().unwrap()
                                ))))
                                .build()
                        )
                        .initializer(None)
                        .build()
                ],
            }])
            .statements(VectorSync::new_sync())
            .build(),
    );
    assert_eq!(format!("{}", stmt), "{\n    int a;\n}\n");
}

#[test]
fn test_stmt_display_compound_with_declare_with_init() {
    let init = Expression::Any(Intern::new("5".to_string()));
    let stmt = Statement::Compound(
        CompoundStatement::builder()
            .declarations(vector_sync![Declaration::Declaration {
                specifiers: SpecifierList::builder()
                    .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Char)])
                    .build(),
                declarators: vector_sync![
                    InitDeclarator::builder()
                        .declarator(
                            Declarator::builder()
                                .pointer(None)
                                .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                    "c".parse().unwrap()
                                ))))
                                .build()
                        )
                        .initializer(Some(Initializer::Expression(Intern::new(init))))
                        .build()
                ],
            }])
            .statements(VectorSync::new_sync())
            .build(),
    );
    assert_eq!(
        format!("{}", stmt),
        r#"{
    char c = 5;
}
"#
    );
}

#[test]
fn test_stmt_display_return_no_value() {
    let stmt = Statement::Return { value: None };
    assert_eq!(format!("{}", stmt), "return;\n");
}

#[test]
fn test_stmt_display_return_with_value() {
    let value = Expression::Any(Intern::new("42".to_string()));
    let stmt = Statement::Return { value: Some(value) };
    assert_eq!(format!("{}", stmt), "return 42;\n");
}

#[test]
fn test_stmt_display_if_no_else() {
    let cond = Expression::Any(Intern::new("true".to_string()));
    let then_branch = Intern::new(Statement::Expression(Expression::Any(Intern::new(
        "pass".to_string(),
    ))));
    let stmt = Statement::If {
        cond,
        then_branch,
        else_branch: None,
    };
    assert_eq!(format!("{}", stmt), "if (true) pass;\n");
}

#[test]
fn test_stmt_display_if_with_else() {
    let cond = Expression::Any(Intern::new("x > 0".to_string()));
    let then_branch = Intern::new(Statement::Return {
        value: Some(Expression::Any(Intern::new("1".to_string()))),
    });
    let else_branch = Intern::new(Statement::Return {
        value: Some(Expression::Any(Intern::new("0".to_string()))),
    });
    let stmt = Statement::If {
        cond,
        then_branch,
        else_branch: Some(else_branch),
    };
    assert_eq!(
        format!("{}", stmt),
        "if (x > 0) return 1;\nelse return 0;\n"
    );
}

#[test]
fn test_stmt_display_while() {
    let cond = Expression::Any(Intern::new("i < 10".to_string()));
    let body = Intern::new(Statement::Expression(Expression::Any(Intern::new(
        "i++".to_string(),
    ))));
    let stmt = Statement::While { cond, body };
    assert_eq!(format!("{}", stmt), "while (i < 10) i++;\n");
}

#[test]
fn test_stmt_display_compound_empty() {
    let stmt = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(VectorSync::new_sync())
            .build(),
    );
    assert_eq!(format!("{}", stmt), "{\n}\n");
}

#[test]
fn test_stmt_display_compound_with_stmts() {
    let stmt1 = Statement::Expression(Expression::Any(Intern::new("a = 1".to_string())));
    let stmt2 = Statement::Return { value: None };
    let stmt = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(VectorSync::new_sync().push_back(stmt1).push_back(stmt2))
            .build(),
    );
    let expected = "{\n    a = 1;\n    return;\n}\n";
    assert_eq!(format!("{}", stmt), expected);
}

#[test]
fn test_stmt_display_nested_if_in_compound() {
    let inner_if = Statement::If {
        cond: Expression::Any(Intern::new("cond".to_string())),
        then_branch: Intern::new(Statement::Return { value: None }),
        else_branch: None,
    };
    let compound = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(vector_sync![inner_if])
            .build(),
    );
    let expected = "{\n    if (cond) return;\n}\n";
    assert_eq!(format!("{}", compound), expected);
}

#[test]
fn test_stmt_display_if_with_compound_body() {
    let cond = Expression::Any(Intern::new("x > 0".to_string()));
    let then_compound = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(
                VectorSync::new_sync()
                    .push_back(Statement::Expression(Expression::Any(Intern::new(
                        "printf(\"positive\")".to_string(),
                    ))))
                    .push_back(Statement::Return {
                        value: Some(Expression::Any(Intern::new("1".to_string()))),
                    }),
            )
            .build(),
    );
    let else_compound = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(
                VectorSync::new_sync()
                    .push_back(Statement::Expression(Expression::Any(Intern::new(
                        "printf(\"non-positive\")".to_string(),
                    ))))
                    .push_back(Statement::Return {
                        value: Some(Expression::Any(Intern::new("0".to_string()))),
                    }),
            )
            .build(),
    );
    let stmt = Statement::If {
        cond,
        then_branch: Intern::new(then_compound),
        else_branch: Some(Intern::new(else_compound)),
    };
    let expected = r#"if (x > 0) {
    printf("positive");
    return 1;
}
else {
    printf("non-positive");
    return 0;
}
"#;
    assert_eq!(format!("{}", stmt), expected);
}

#[test]
fn test_stmt_display_while_with_compound_body() {
    let cond = Expression::Any(Intern::new("i < 10".to_string()));
    let body_compound = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(
                VectorSync::new_sync()
                    .push_back(Statement::Expression(Expression::Any(Intern::new(
                        "printf(\"%d\\n\", i)".to_string(),
                    ))))
                    .push_back(Statement::Expression(Expression::Any(Intern::new(
                        "i++".to_string(),
                    )))),
            )
            .build(),
    );
    let stmt = Statement::While {
        cond,
        body: Intern::new(body_compound),
    };
    let expected = "while (i < 10) {\n    printf(\"%d\\n\", i);\n    i++;\n}\n";
    assert_eq!(format!("{}", stmt), expected);
}

#[test]
fn test_stmt_display_label() {
    let stmt = Statement::Label {
        label: Intern::new("loop_start".parse().unwrap()),
        stmt: Intern::new(Statement::Break),
    };
    let output = format!("{}", stmt);
    assert_eq!(output, "loop_start: break;\n");
}

#[test]
fn test_stmt_display_goto() {
    let stmt = Statement::Goto(Intern::new("loop_start".parse().unwrap()));
    assert_eq!(format!("{}", stmt), "goto loop_start;\n");
}

#[test]
fn test_stmt_display_for() {
    let init = ForInit::Declaration(Declaration::Declaration {
        specifiers: SpecifierList::builder()
            .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
            .build(),
        declarators: vector_sync![
            InitDeclarator::builder()
                .declarator(
                    Declarator::builder()
                        .pointer(None)
                        .direct(DirectDeclarator::Identifier(Some(Intern::new(
                            "i".parse().unwrap()
                        ))))
                        .build()
                )
                .initializer(Some(Initializer::Expression(Intern::new(Expression::Any(
                    Intern::new("0".to_string()),
                )))))
                .build()
        ],
    });
    let cond = Expression::Binary {
        left: Intern::new(Expression::Any(Intern::new("i".to_string()))),
        op: BinaryOperator::Lt,
        right: Intern::new(Expression::Any(Intern::new("10".to_string()))),
    };
    let update = Expression::Unary {
        op: UnaryOperator::Inc { post: true },
        arg: Intern::new(Expression::Any(Intern::new("i".to_string()))),
    };
    let body = Statement::Expression(Expression::Any(Intern::new(
        "printf(\"%d\\n\", i)".to_string(),
    )));
    let stmt = Statement::For {
        init: Some(init),
        cond: Some(cond),
        update: Some(update),
        body: Intern::new(body),
    };
    assert_eq!(
        format!("{}", stmt),
        "for (int i = 0; i < 10; i++) printf(\"%d\\n\", i);\n"
    );
}

#[test]
fn test_stmt_display_do_while() {
    let body = Statement::Expression(Expression::Any(Intern::new(
        "printf(\"hello\")".to_string(),
    )));
    let cond = Expression::Any(Intern::new("0".to_string()));
    let stmt = Statement::DoWhile {
        body: Intern::new(body),
        cond,
    };
    assert_eq!(
        format!("{}", stmt),
        r#"do printf("hello");
while (0);
"#
    );
}

#[test]
fn test_stmt_display_switch() {
    let cond = Expression::Any(Intern::new("x".to_string()));
    let case1_stmt = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(
                VectorSync::new_sync()
                    .push_back(Statement::Expression(Expression::Any(Intern::new(
                        "printf(\"one\")".to_string(),
                    ))))
                    .push_back(Statement::Expression(Expression::Any(Intern::new(
                        "break".to_string(),
                    )))),
            )
            .build(),
    );
    let case2_stmt = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(
                VectorSync::new_sync()
                    .push_back(Statement::Expression(Expression::Any(Intern::new(
                        "printf(\"two\")".to_string(),
                    ))))
                    .push_back(Statement::Expression(Expression::Any(Intern::new(
                        "break".to_string(),
                    )))),
            )
            .build(),
    );
    let default_stmt = Statement::Expression(Expression::Any(Intern::new(
        "printf(\"other\")".to_string(),
    )));
    let body = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(
                VectorSync::new_sync()
                    .push_back(Statement::Case {
                        expr: Expression::Any(Intern::new("1".to_string())),
                        stmt: Intern::new(case1_stmt),
                    })
                    .push_back(Statement::Case {
                        expr: Expression::Any(Intern::new("2".to_string())),
                        stmt: Intern::new(case2_stmt),
                    })
                    .push_back(Statement::Default(Intern::new(default_stmt))),
            )
            .build(),
    );
    let stmt = Statement::Switch {
        cond,
        body: Intern::new(body),
    };
    let expected = r#"switch (x)
{
    case 1: {
        printf("one");
        break;
    }
    case 2: {
        printf("two");
        break;
    }
    default: printf("other");
}
"#;
    assert_eq!(format!("{}", stmt), expected);
}

#[test]
fn test_statement_break() {
    let stmt = Statement::Break;
    assert_eq!(format!("{}", stmt), "break;\n");
}

#[test]
fn test_statement_continue() {
    let stmt = Statement::Continue;
    assert_eq!(format!("{}", stmt), "continue;\n");
}

#[test]
fn test_pretty_print_compound() {
    let inner_stmt = Statement::Expression(Expression::Any(Intern::new("x".to_string())));
    let compound = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(vector_sync![inner_stmt])
            .build(),
    );
    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&compound));
    assert_eq!(output, "{\n    x;\n}\n");
}

#[test]
fn test_pretty_print_nested_compound() {
    let inner_stmt = Statement::Expression(Expression::Any(Intern::new("y".to_string())));
    let inner_compound = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(vector_sync![inner_stmt])
            .build(),
    );
    let outer_stmt = Statement::Expression(Expression::Any(Intern::new("x".to_string())));
    let outer_compound = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(
                VectorSync::new_sync()
                    .push_back(outer_stmt)
                    .push_back(inner_compound),
            )
            .build(),
    );
    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&outer_compound));
    assert_eq!(
        output,
        r#"{
    x;
    {
        y;
    }
}
"#
    );
}

#[test]
fn test_pretty_print_if() {
    let cond = Expression::Any(Intern::new("x".to_string()));
    let then_stmt = Statement::Expression(Expression::Any(Intern::new("y".to_string())));
    let if_stmt = Statement::If {
        cond,
        then_branch: Intern::new(then_stmt),
        else_branch: None,
    };
    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&if_stmt));
    assert_eq!(output, "if (x) y;\n");
}

#[test]
fn test_for_init_expression_display() {
    // Test ForInit::Expression display
    let expr = Expression::Identifier(Intern::new("i".parse().unwrap()));
    let for_init = ForInit::Expression(expr);
    assert_eq!(format!("{}", for_init), "i");
}

#[test]
fn test_for_init_declaration_no_initializer() {
    // Test ForInit::Declaration without initializer (line 486 coverage)
    let for_init = ForInit::Declaration(Declaration::Declaration {
        specifiers: SpecifierList::builder()
            .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
            .build(),
        declarators: vector_sync![
            InitDeclarator::builder()
                .declarator(
                    Declarator::builder()
                        .pointer(None)
                        .direct(DirectDeclarator::Identifier(Some(Intern::new(
                            "j".parse().unwrap()
                        ))))
                        .build()
                )
                .initializer(None)
                .build()
        ],
    });
    assert_eq!(format!("{}", for_init), "int j");
}

#[test]
fn test_for_init_static_assert() {
    // Test ForInit::Declaration with StaticAssert (lines 493-494 coverage)
    let for_init = ForInit::Declaration(Declaration::StaticAssert(StaticAssertDeclaration {
        condition: Intern::new(Expression::Any(Intern::new("sizeof(int) == 4".to_string()))),
        message: Intern::new("int must be 4 bytes".to_string()),
    }));
    assert_eq!(
        format!("{}", for_init),
        "_Static_assert(sizeof(int) == 4, int must be 4 bytes)"
    );
}

#[test]
fn test_for_init_empty_declaration() {
    // Test ForInit::Declaration with Empty (line 496 coverage)
    let for_init = ForInit::Declaration(Declaration::Empty);
    assert_eq!(format!("{}", for_init), "");
}
