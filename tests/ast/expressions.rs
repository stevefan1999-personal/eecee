use eecee::ast::*;
use internment::Intern;
use rpds::{VectorSync, vector_sync};

#[test]
fn test_expr_display_any() {
    let expr = Expression::Any(Intern::new("variable".to_string()));
    assert_eq!(format!("{}", expr), "variable");
}

#[test]
fn test_expr_display_comma_single() {
    let exprs = vector_sync![Expression::Any(Intern::new("a".to_string()))];
    let expr = Expression::Comma(exprs);
    assert_eq!(format!("{}", expr), "a");
}

#[test]
fn test_expr_display_comma_multiple() {
    let exprs = VectorSync::new_sync()
        .push_back(Expression::Any(Intern::new("a".to_string())))
        .push_back(Expression::Any(Intern::new("b".to_string())))
        .push_back(Expression::Any(Intern::new("c".to_string())));
    let expr = Expression::Comma(exprs);
    assert_eq!(format!("{}", expr), "a, b, c");
}

#[test]
fn test_expr_display_comma_empty() {
    let expr = Expression::Comma(VectorSync::new_sync());
    assert_eq!(format!("{}", expr), "");
}

#[test]
fn test_expr_display_factor() {
    let inner = Intern::new(Expression::Any(Intern::new("x + y".to_string())));
    let expr = Expression::Factor(inner);
    assert_eq!(format!("{}", expr), "(x + y)");
}

#[test]
fn test_expr_display_call_no_args() {
    let func = Intern::new(Expression::Any(Intern::new("func".to_string())));
    let args = Intern::new(Expression::Comma(VectorSync::new_sync()));
    let expr = Expression::Call { func, args };
    assert_eq!(format!("{}", expr), "func()");
}

#[test]
fn test_expr_display_call_with_args() {
    let func = Intern::new(Expression::Any(Intern::new("printf".to_string())));
    let args = Intern::new(Expression::Comma(vector_sync![Expression::Any(
        Intern::new("\"hello\"".to_string(),)
    )]));
    let expr = Expression::Call { func, args };
    assert_eq!(format!("{}", expr), "printf(\"hello\")");
}

#[test]
fn test_expr_display_unary_prefix() {
    let arg = Intern::new(Expression::Any(Intern::new("x".to_string())));
    let expr = Expression::Unary {
        op: UnaryOperator::Neg,
        arg,
    };
    assert_eq!(format!("{}", expr), "-x");
}

#[test]
fn test_expr_display_unary_postfix() {
    let arg = Intern::new(Expression::Any(Intern::new("i".to_string())));
    let expr = Expression::Unary {
        op: UnaryOperator::Inc { post: true },
        arg,
    };
    assert_eq!(format!("{}", expr), "i++");
}

#[test]
fn test_expr_display_binary() {
    let left = Intern::new(Expression::Any(Intern::new("a".to_string())));
    let right = Intern::new(Expression::Any(Intern::new("b".to_string())));
    let expr = Expression::Binary {
        left,
        op: BinaryOperator::Mul,
        right,
    };
    assert_eq!(format!("{}", expr), "a * b");
}

#[test]
fn test_expr_display_binary_assign() {
    let left = Intern::new(Expression::Any(Intern::new("x".to_string())));
    let right = Intern::new(Expression::Any(Intern::new("5".to_string())));
    let expr = Expression::Binary {
        left,
        op: BinaryOperator::Assign,
        right,
    };
    assert_eq!(format!("{}", expr), "x = 5");
}

#[test]
fn test_expr_display_ternary() {
    let cond = Intern::new(Expression::Any(Intern::new("x > 0".to_string())));
    let then_branch = Intern::new(Expression::Any(Intern::new("1".to_string())));
    let else_branch = Intern::new(Expression::Any(Intern::new("0".to_string())));
    let expr = Expression::Ternary {
        cond,
        then_branch,
        else_branch,
    };
    assert_eq!(format!("{}", expr), "x > 0 ? 1 : 0");
}

#[test]
fn test_expr_display_nested() {
    // Nested: (a + b) * c
    let a = Intern::new(Expression::Any(Intern::new("a".to_string())));
    let b = Intern::new(Expression::Any(Intern::new("b".to_string())));
    let add = Intern::new(Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: b,
    });
    let factor = Intern::new(Expression::Factor(add));
    let c = Intern::new(Expression::Any(Intern::new("c".to_string())));
    let expr = Expression::Binary {
        left: factor,
        op: BinaryOperator::Mul,
        right: c,
    };
    assert_eq!(format!("{}", expr), "(a + b) * c");
}

#[test]
fn test_expr_display_complex_call() {
    // func(a, b + c)
    let func = Intern::new(Expression::Any(Intern::new("func".to_string())));
    let a = Expression::Any(Intern::new("a".to_string()));
    let b = Intern::new(Expression::Any(Intern::new("b".to_string())));
    let c = Intern::new(Expression::Any(Intern::new("c".to_string())));
    let add = Expression::Binary {
        left: b,
        op: BinaryOperator::Add,
        right: c,
    };
    let args = Intern::new(Expression::Comma(
        VectorSync::new_sync().push_back(a).push_back(add),
    ));
    let expr = Expression::Call { func, args };
    assert_eq!(format!("{}", expr), "func(a, b + c)");
}

#[test]
fn test_expr_display_member() {
    let object = Intern::new(Expression::Any(Intern::new("obj".to_string())));
    let expr = Expression::Member {
        object,
        field: Intern::new("field".to_string()),
    };
    assert_eq!(format!("{}", expr), "obj.field");
}

#[test]
fn test_expr_display_ptr_member() {
    let object = Intern::new(Expression::Any(Intern::new("ptr".to_string())));
    let expr = Expression::PtrMember {
        object,
        field: Intern::new("field".to_string()),
    };
    assert_eq!(format!("{}", expr), "ptr->field");
}

#[test]
fn test_expr_display_cast() {
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();
    let type_name = Intern::new(TypeName::builder().specifiers(sql).declarator(None).build());
    let expr = Intern::new(Expression::Any(Intern::new("x".to_string())));
    let cast_expr = Expression::Cast { type_name, expr };
    assert_eq!(format!("{}", cast_expr), "(int)x");
}

#[test]
fn test_expr_display_array_access() {
    let array = Intern::new(Expression::Any(Intern::new("arr".to_string())));
    let index = Intern::new(Expression::Any(Intern::new("i".to_string())));
    let array_expr = Expression::ArrayAccess { expr: array, index };
    assert_eq!(format!("{}", array_expr), "arr[i]");
}

#[test]
fn test_expression_identifier() {
    let expr = Expression::Identifier(Intern::new("myvar".parse().unwrap()));
    assert_eq!(format!("{}", expr), "myvar");
}

#[test]
fn test_expression_constant() {
    let const_val = Constant::Integer(Intern::new("100".to_string()));
    let expr = Expression::Constant(const_val);
    assert_eq!(format!("{}", expr), "100");
}

#[test]
fn test_expression_string_literal() {
    let str_lit = StringLiteral::String(Intern::new("test".to_string()));
    let expr = Expression::StringLiteral(str_lit);
    assert_eq!(format!("{}", expr), "\"test\"");
}

#[test]
fn test_expression_sizeof_expr() {
    let inner = Intern::new(Expression::Any(Intern::new("x".to_string())));
    let expr = Expression::SizeofExpr(inner);
    assert_eq!(format!("{}", expr), "sizeof x");
}

#[test]
fn test_expression_sizeof_type() {
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();
    let type_name = Intern::new(TypeName::builder().specifiers(sql).declarator(None).build());
    let expr = Expression::SizeofType(type_name);
    assert_eq!(format!("{}", expr), "sizeof(int)");
}

#[test]
fn test_expression_alignof_type() {
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Double)])
        .build();
    let type_name = Intern::new(TypeName::builder().specifiers(sql).declarator(None).build());
    let expr = Expression::AlignofType(type_name);
    assert_eq!(format!("{}", expr), "_Alignof(double)");
}

#[test]
fn test_constant_display() {
    let int_const = Constant::Integer(Intern::new("42".to_string()));
    assert_eq!(format!("{}", int_const), "42");

    let char_const = Constant::Character(Intern::new("a".to_string()));
    assert_eq!(format!("{}", char_const), "'a'");

    let float_const = Constant::Floating(Intern::new("3.14".to_string()));
    assert_eq!(format!("{}", float_const), "3.14");
}

#[test]
fn test_string_literal_display() {
    let str_lit = StringLiteral::String(Intern::new("hello".to_string()));
    assert_eq!(format!("{}", str_lit), "\"hello\"");

    let func_name = StringLiteral::FuncName;
    assert_eq!(format!("{}", func_name), "__func__");
}

#[test]
fn test_generic_selection() {
    // _Generic(x, int: 1, float: 2, default: 0)
    let gen_sel = GenericSelection::builder()
        .expression(Intern::new(Expression::Identifier(Intern::new(
            "x".parse().unwrap(),
        ))))
        .associations(
            VectorSync::new_sync()
                .push_back(GenericAssociation::Type {
                    type_name: Intern::new(
                        TypeName::builder()
                            .specifiers(
                                SpecifierList::builder()
                                    .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                                    .build(),
                            )
                            .declarator(None)
                            .build(),
                    ),
                    expression: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
                        "1".to_string(),
                    )))),
                })
                .push_back(GenericAssociation::Type {
                    type_name: Intern::new(
                        TypeName::builder()
                            .specifiers(
                                SpecifierList::builder()
                                    .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Float)])
                                    .build(),
                            )
                            .declarator(None)
                            .build(),
                    ),
                    expression: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
                        "2".to_string(),
                    )))),
                })
                .push_back(GenericAssociation::Default(Intern::new(
                    Expression::Constant(Constant::Integer(Intern::new("0".to_string()))),
                ))),
        )
        .build();

    let output = format!("{}", gen_sel);
    assert_eq!(output, "_Generic(x, int: 1, float: 2, default: 0)");
}

#[test]
fn test_compound_literal() {
    // (struct point){ .x = 1, .y = 2 }
    let type_name = Intern::new(
        TypeName::builder()
            .specifiers(
                SpecifierList::builder()
                    .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Struct(
                        StructOrUnionSpecifier::builder()
                            .name(Some(Intern::new("point".parse().unwrap())))
                            .declarations(None)
                            .build(),
                    ))])
                    .build(),
            )
            .declarator(None)
            .build(),
    );

    let initializer = Intern::new(Initializer::List {
        items: VectorSync::new_sync()
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "x".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::Constant(Constant::Integer(Intern::new("1".to_string()))),
                    ))))
                    .build(),
            )
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "y".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::Constant(Constant::Integer(Intern::new("2".to_string()))),
                    ))))
                    .build(),
            ),
        trailing_comma: false,
    });

    let expr = Expression::CompoundLiteral {
        type_name,
        initializer,
    };
    let output = format!("{}", expr);
    println!("{}", output);
    assert_eq!(output, "(struct point){ .x = 1, .y = 2 }");
}

#[test]
fn test_complex_expression_tree() {
    // ((a + b) * c) > (d - e)
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));
    let e = Intern::new(Expression::Identifier(Intern::new("e".parse().unwrap())));

    let add = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: b,
    };
    let add_factor = Expression::Factor(Intern::new(add));
    let mul = Expression::Binary {
        left: Intern::new(add_factor),
        op: BinaryOperator::Mul,
        right: c,
    };
    let mul_factor = Expression::Factor(Intern::new(mul));

    let sub = Expression::Binary {
        left: d,
        op: BinaryOperator::Sub,
        right: e,
    };
    let sub_factor = Expression::Factor(Intern::new(sub));

    let cmp = Expression::Binary {
        left: Intern::new(mul_factor),
        op: BinaryOperator::Gt,
        right: Intern::new(sub_factor),
    };

    assert_eq!(format!("{}", cmp), "((a + b) * c) > (d - e)");
}

#[test]
fn test_expression_generic_display() {
    // Test Expression::Generic display
    let gen_sel = GenericSelection::builder()
        .expression(Intern::new(Expression::Identifier(Intern::new(
            "x".parse().unwrap(),
        ))))
        .associations(vector_sync![GenericAssociation::Default(Intern::new(
            Expression::Constant(Constant::Integer(Intern::new("0".to_string()))),
        ))])
        .build();
    let gen_expr = Expression::Generic(gen_sel);
    let output = format!("{}", gen_expr);
    assert_eq!(output, "_Generic(x, default: 0)");
}
