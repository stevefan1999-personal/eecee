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

#[test]
fn test_expression_precedence_parentheses() {
    // Test that multiplication has higher precedence than addition: a + b * c should be a + (b * c)
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));

    let mul = Expression::Binary {
        left: b,
        op: BinaryOperator::Mul,
        right: c,
    };
    let add = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: Intern::new(mul),
    };

    assert_eq!(format!("{}", add), "a + b * c");
}

#[test]
fn test_expression_precedence_parentheses_needed() {
    // Test that parentheses are added when needed: (a + b) * c
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));

    let add = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: b,
    };
    let mul = Expression::Binary {
        left: Intern::new(add),
        op: BinaryOperator::Mul,
        right: c,
    };

    assert_eq!(format!("{}", mul), "(a + b) * c");
}

#[test]
fn test_expression_precedence_assignment_right_associative() {
    // Test right associativity of assignment: a = b = c should be a = (b = c)
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));

    let assign2 = Expression::Binary {
        left: b,
        op: BinaryOperator::Assign,
        right: c,
    };
    let assign1 = Expression::Binary {
        left: a,
        op: BinaryOperator::Assign,
        right: Intern::new(assign2),
    };

    assert_eq!(format!("{}", assign1), "a = b = c");
}

#[test]
fn test_expression_precedence_ternary() {
    // Test ternary operator precedence: a ? b : c + d should be a ? b : (c + d)
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));

    let add = Expression::Binary {
        left: c,
        op: BinaryOperator::Add,
        right: d,
    };
    let ternary = Expression::Ternary {
        cond: a,
        then_branch: b,
        else_branch: Intern::new(add),
    };

    assert_eq!(format!("{}", ternary), "a ? b : c + d");
}

#[test]
fn test_expression_precedence_ternary_parentheses_needed() {
    // Test ternary with parentheses when needed: (a + b) ? c : d
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));

    let add = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: b,
    };
    let ternary = Expression::Ternary {
        cond: Intern::new(add),
        then_branch: c,
        else_branch: d,
    };

    assert_eq!(format!("{}", ternary), "a + b ? c : d");
}

#[test]
fn test_cast_precedence() {
    // Test cast precedence: (int)a + b should display as (int)a + b (no extra parens needed)
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();
    let type_name = Intern::new(TypeName::builder().specifiers(sql).declarator(None).build());
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let cast_a = Expression::Cast { type_name, expr: a };
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let add = Expression::Binary {
        left: Intern::new(cast_a),
        op: BinaryOperator::Add,
        right: b,
    };
    assert_eq!(format!("{}", add), "(int)a + b");
}

#[test]
fn test_cast_precedence_multiplication() {
    // Test cast with multiplication: (int)a * b should display as (int)a * b
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();
    let type_name = Intern::new(TypeName::builder().specifiers(sql).declarator(None).build());
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let cast_a = Expression::Cast { type_name, expr: a };
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let mul = Expression::Binary {
        left: Intern::new(cast_a),
        op: BinaryOperator::Mul,
        right: b,
    };
    assert_eq!(format!("{}", mul), "(int)a * b");
}

#[test]
fn test_cast_precedence_multiplication_higher() {
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();
    let type_name = Intern::new(TypeName::builder().specifiers(sql).declarator(None).build());
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let mul = Expression::Binary {
        left: a,
        op: BinaryOperator::Mul,
        right: b,
    };
    let cast_mul = Expression::Cast {
        type_name,
        expr: mul.into(),
    };
    assert_eq!(format!("{}", cast_mul), "(int)(a * b)");
}

#[test]
fn test_cast_precedence_pointer_arithmetic() {
    // Test cast precedence with pointer arithmetic: (char*)heap + offset should be ((char*)heap) + offset
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Char)])
        .build();
    let pointer = Pointer::builder()
        .qualifiers(VectorSync::new_sync())
        .next(None)
        .build();
    let type_name = Intern::new(
        TypeName::builder()
            .specifiers(sql)
            .declarator(Some(
                AbstractDeclarator::builder()
                    .pointer(Some(pointer))
                    .direct(None)
                    .build(),
            ))
            .build(),
    );
    let heap = Intern::new(Expression::Identifier(Intern::new("heap".parse().unwrap())));
    let cast_heap = Expression::Cast {
        type_name,
        expr: heap,
    };
    let offset = Intern::new(Expression::Identifier(Intern::new(
        "offset".parse().unwrap(),
    )));
    let add = Expression::Binary {
        left: Intern::new(cast_heap),
        op: BinaryOperator::Add,
        right: offset,
    };
    assert_eq!(format!("{}", add), "(char *)heap + offset");
}

#[test]
fn test_cast_precedence_with_factor() {
    // Test cast precedence where inner expression needs parentheses: (char*)(heap + offset)
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Char)])
        .build();
    let pointer = Pointer::builder()
        .qualifiers(VectorSync::new_sync())
        .next(None)
        .build();
    let type_name = Intern::new(
        TypeName::builder()
            .specifiers(sql)
            .declarator(Some(
                AbstractDeclarator::builder()
                    .pointer(Some(pointer))
                    .direct(None)
                    .build(),
            ))
            .build(),
    );
    let heap = Intern::new(Expression::Identifier(Intern::new("heap".parse().unwrap())));
    let offset = Intern::new(Expression::Identifier(Intern::new(
        "offset".parse().unwrap(),
    )));
    let add = Expression::Binary {
        left: heap,
        op: BinaryOperator::Add,
        right: offset,
    };
    let cast_add = Expression::Cast {
        type_name,
        expr: Intern::new(add),
    };
    assert_eq!(format!("{}", cast_add), "(char *)(heap + offset)");
}

#[test]
fn test_invalid_identifier_try_from() {
    // Test TryFrom<String> for Identifier with invalid string to cover map closure
    let result = Identifier::try_from("123invalid".to_string());
    assert!(result.is_err());
}

#[test]
fn test_binary_operator_precedence_assignment() {
    // Test precedence for assignment operators
    assert_eq!(BinaryOperator::Assign.precedence(), 2);
    assert_eq!(BinaryOperator::AddAssign.precedence(), 2);
}

#[test]
fn test_binary_operator_associativity() {
    // Test is_left_associative for right-associative operator
    assert!(!BinaryOperator::Assign.is_left_associative());
    // And for left-associative
    assert!(BinaryOperator::Add.is_left_associative());
}

#[test]
fn test_expression_display_binary_no_parens_right() {
    // Test binary display where right doesn't need parens
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let mul = Expression::Binary {
        left: b,
        op: BinaryOperator::Mul,
        right: c,
    };
    let add = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: Intern::new(mul),
    };
    assert_eq!(format!("{}", add), "a + b * c");
}

#[test]
fn test_expression_display_ternary_no_parens_else() {
    // Test ternary display where else_branch doesn't need parens
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));
    let add = Expression::Binary {
        left: c,
        op: BinaryOperator::Add,
        right: d,
    };
    let ternary = Expression::Ternary {
        cond: a,
        then_branch: b,
        else_branch: Intern::new(add),
    };
    assert_eq!(format!("{}", ternary), "a ? b : c + d");
}

#[test]
fn test_expression_display_cast_no_parens() {
    // Test cast display where expr doesn't need parens
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();
    let type_name = Intern::new(TypeName::builder().specifiers(sql).declarator(None).build());
    let expr = Intern::new(Expression::Identifier(Intern::new("x".parse().unwrap())));
    let cast_expr = Expression::Cast { type_name, expr };
    assert_eq!(format!("{}", cast_expr), "(int)x");
}

#[test]
fn test_expression_display_array_access() {
    // Test array access display
    let array = Intern::new(Expression::Identifier(Intern::new("arr".parse().unwrap())));
    let index = Intern::new(Expression::Identifier(Intern::new("i".parse().unwrap())));
    let array_expr = Expression::ArrayAccess { expr: array, index };
    assert_eq!(format!("{}", array_expr), "arr[i]");
}

#[test]
fn test_expression_display_sizeof_expr() {
    // Test sizeof expr display
    let inner = Intern::new(Expression::Identifier(Intern::new("x".parse().unwrap())));
    let expr = Expression::SizeofExpr(inner);
    assert_eq!(format!("{}", expr), "sizeof x");
}

#[test]
fn test_binary_operator_precedence_shift() {
    // Test precedence for shift operators
    assert_eq!(BinaryOperator::Shl.precedence(), 11);
    assert_eq!(BinaryOperator::Shr.precedence(), 11);
}

#[test]
fn test_binary_operator_precedence_unary() {
    // Test precedence for unary operators in BinaryOperator enum
    assert_eq!(BinaryOperator::Not.precedence(), 15);
    assert_eq!(BinaryOperator::LogicalNot.precedence(), 15);
    assert_eq!(BinaryOperator::Inc.precedence(), 15);
    assert_eq!(BinaryOperator::Dec.precedence(), 15);
}

#[test]
fn test_expression_precedence_comma() {
    // Test comma expression precedence
    let a = Expression::Identifier(Intern::new("a".parse().unwrap()));
    let b = Expression::Identifier(Intern::new("b".parse().unwrap()));
    let comma = Expression::Comma(vector_sync![a, b]);
    assert_eq!(comma.precedence(), 1);
}

#[test]
fn test_expression_display_binary_right_parens() {
    // Test binary display where right side needs parentheses
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let mul = Expression::Binary {
        left: b,
        op: BinaryOperator::Mul,
        right: c,
    };
    let add = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: Intern::new(mul),
    };
    assert_eq!(format!("{}", add), "a + b * c");
}

#[test]
fn test_expression_display_ternary_branches_parens() {
    // Test ternary display where branches need parentheses
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));
    let add1 = Expression::Binary {
        left: b,
        op: BinaryOperator::Add,
        right: c,
    };
    let add2 = Expression::Binary {
        left: c,
        op: BinaryOperator::Add,
        right: d,
    };
    let ternary = Expression::Ternary {
        cond: a,
        then_branch: Intern::new(add1),
        else_branch: Intern::new(add2),
    };
    assert_eq!(format!("{}", ternary), "a ? b + c : c + d");
}

#[test]
fn test_expression_precedence_logical_or() {
    // Test precedence: logical OR has lower precedence than logical AND
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let and = Expression::Binary {
        left: b,
        op: BinaryOperator::LogicalAnd,
        right: c,
    };
    let or = Expression::Binary {
        left: a,
        op: BinaryOperator::LogicalOr,
        right: Intern::new(and),
    };
    assert_eq!(format!("{}", or), "a || b && c");
}

#[test]
fn test_expression_precedence_logical_and() {
    // Test precedence: logical AND has lower precedence than bitwise OR
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let bitwise_or = Expression::Binary {
        left: b,
        op: BinaryOperator::Or,
        right: c,
    };
    let and = Expression::Binary {
        left: a,
        op: BinaryOperator::LogicalAnd,
        right: Intern::new(bitwise_or),
    };
    assert_eq!(format!("{}", and), "a && b | c");
}

#[test]
fn test_expression_precedence_bitwise_or() {
    // Test precedence: bitwise OR has lower precedence than bitwise XOR
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let xor = Expression::Binary {
        left: b,
        op: BinaryOperator::Xor,
        right: c,
    };
    let or = Expression::Binary {
        left: a,
        op: BinaryOperator::Or,
        right: Intern::new(xor),
    };
    assert_eq!(format!("{}", or), "a | b ^ c");
}

#[test]
fn test_expression_precedence_bitwise_xor() {
    // Test precedence: bitwise XOR has lower precedence than bitwise AND
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let and = Expression::Binary {
        left: b,
        op: BinaryOperator::And,
        right: c,
    };
    let xor = Expression::Binary {
        left: a,
        op: BinaryOperator::Xor,
        right: Intern::new(and),
    };
    assert_eq!(format!("{}", xor), "a ^ b & c");
}

#[test]
fn test_expression_precedence_bitwise_and() {
    // Test precedence: bitwise AND has lower precedence than equality
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let eq = Expression::Binary {
        left: b,
        op: BinaryOperator::Eq,
        right: c,
    };
    let and = Expression::Binary {
        left: a,
        op: BinaryOperator::And,
        right: Intern::new(eq),
    };
    assert_eq!(format!("{}", and), "a & b == c");
}

#[test]
fn test_expression_precedence_equality() {
    // Test precedence: equality has lower precedence than relational
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let lt = Expression::Binary {
        left: b,
        op: BinaryOperator::Lt,
        right: c,
    };
    let eq = Expression::Binary {
        left: a,
        op: BinaryOperator::Eq,
        right: Intern::new(lt),
    };
    assert_eq!(format!("{}", eq), "a == b < c");
}

#[test]
fn test_expression_precedence_relational() {
    // Test precedence: relational has lower precedence than shift
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let shift = Expression::Binary {
        left: b,
        op: BinaryOperator::Shl,
        right: c,
    };
    let lt = Expression::Binary {
        left: a,
        op: BinaryOperator::Lt,
        right: Intern::new(shift),
    };
    assert_eq!(format!("{}", lt), "a < b << c");
}

#[test]
fn test_expression_display_binary_shift() {
    // Test binary display with shift operators
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let shift = Expression::Binary {
        left: a,
        op: BinaryOperator::Shl,
        right: b,
    };
    assert_eq!(format!("{}", shift), "a << b");
}

#[test]
fn test_expression_display_binary_logical() {
    // Test binary display with logical operators
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let logical_or = Expression::Binary {
        left: a,
        op: BinaryOperator::LogicalOr,
        right: b,
    };
    assert_eq!(format!("{}", logical_or), "a || b");
}

#[test]
fn test_expression_display_ternary_cond_parens() {
    // Test ternary display where condition needs parentheses
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));
    let assign = Expression::Binary {
        left: a,
        op: BinaryOperator::Assign,
        right: b,
    };
    let ternary = Expression::Ternary {
        cond: Intern::new(assign),
        then_branch: c,
        else_branch: d,
    };
    assert_eq!(format!("{}", ternary), "(a = b) ? c : d");
}

#[test]
fn test_expression_precedence_complex_nested() {
    // Test complex nested precedence: a + b * c < d && e || f
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));
    let e = Intern::new(Expression::Identifier(Intern::new("e".parse().unwrap())));
    let f = Intern::new(Expression::Identifier(Intern::new("f".parse().unwrap())));

    let mul = Expression::Binary {
        left: b,
        op: BinaryOperator::Mul,
        right: c,
    };
    let add = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: Intern::new(mul),
    };
    let lt = Expression::Binary {
        left: Intern::new(add),
        op: BinaryOperator::Lt,
        right: d,
    };
    let and = Expression::Binary {
        left: Intern::new(lt),
        op: BinaryOperator::LogicalAnd,
        right: e,
    };
    let or = Expression::Binary {
        left: Intern::new(and),
        op: BinaryOperator::LogicalOr,
        right: f,
    };

    assert_eq!(format!("{}", or), "a + b * c < d && e || f");
}

#[test]
fn test_expression_precedence_cast_in_complex() {
    // Test cast precedence in complex expression: (int)a + b * c
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();
    let type_name = Intern::new(TypeName::builder().specifiers(sql).declarator(None).build());
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));

    let cast_a = Expression::Cast { type_name, expr: a };
    let mul = Expression::Binary {
        left: b,
        op: BinaryOperator::Mul,
        right: c,
    };
    let add = Expression::Binary {
        left: Intern::new(cast_a),
        op: BinaryOperator::Add,
        right: Intern::new(mul),
    };

    assert_eq!(format!("{}", add), "(int)a + b * c");
}

#[test]
fn test_expression_precedence_ternary_with_cast() {
    // Test ternary with cast: (int)a ? b + c : d * e
    let sql = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();
    let type_name = Intern::new(TypeName::builder().specifiers(sql).declarator(None).build());
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));
    let e = Intern::new(Expression::Identifier(Intern::new("e".parse().unwrap())));

    let cast_a = Expression::Cast { type_name, expr: a };
    let add = Expression::Binary {
        left: b,
        op: BinaryOperator::Add,
        right: c,
    };
    let mul = Expression::Binary {
        left: d,
        op: BinaryOperator::Mul,
        right: e,
    };
    let ternary = Expression::Ternary {
        cond: Intern::new(cast_a),
        then_branch: Intern::new(add),
        else_branch: Intern::new(mul),
    };

    assert_eq!(format!("{}", ternary), "(int)a ? b + c : d * e");
}

#[test]
fn test_expression_precedence_assignment_chain() {
    // Test assignment chain: a = b = c + d
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));

    let add = Expression::Binary {
        left: c,
        op: BinaryOperator::Add,
        right: d,
    };
    let assign2 = Expression::Binary {
        left: b,
        op: BinaryOperator::Assign,
        right: Intern::new(add),
    };
    let assign1 = Expression::Binary {
        left: a,
        op: BinaryOperator::Assign,
        right: Intern::new(assign2),
    };

    assert_eq!(format!("{}", assign1), "a = b = c + d");
}

#[test]
fn test_expression_precedence_mixed_arithmetic() {
    // Test mixed arithmetic: a + b * c - d / e
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));
    let e = Intern::new(Expression::Identifier(Intern::new("e".parse().unwrap())));

    let mul = Expression::Binary {
        left: b,
        op: BinaryOperator::Mul,
        right: c,
    };
    let add = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: Intern::new(mul),
    };
    let div = Expression::Binary {
        left: d,
        op: BinaryOperator::Div,
        right: e,
    };
    let sub = Expression::Binary {
        left: Intern::new(add),
        op: BinaryOperator::Sub,
        right: Intern::new(div),
    };

    assert_eq!(format!("{}", sub), "a + b * c - d / e");
}

#[test]
fn test_expression_precedence_arithmetic_parentheses() {
    // Test (2+3)*4 without explicit factor - parentheses added automatically
    let two = Intern::new(Expression::Constant(Constant::Integer(Intern::new(
        "2".to_string(),
    ))));
    let three = Intern::new(Expression::Constant(Constant::Integer(Intern::new(
        "3".to_string(),
    ))));
    let four = Intern::new(Expression::Constant(Constant::Integer(Intern::new(
        "4".to_string(),
    ))));

    let add = Expression::Binary {
        left: two,
        op: BinaryOperator::Add,
        right: three,
    };
    let mul = Expression::Binary {
        left: Intern::new(add),
        op: BinaryOperator::Mul,
        right: four,
    };

    assert_eq!(format!("{}", mul), "(2 + 3) * 4");
}

#[test]
fn test_expression_precedence_left_associative_chain() {
    // Test left associative chain: a + b + c (no parentheses needed)
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));

    let add1 = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: b,
    };
    let add2 = Expression::Binary {
        left: Intern::new(add1),
        op: BinaryOperator::Add,
        right: c,
    };

    assert_eq!(format!("{}", add2), "a + b + c");
}

#[test]
fn test_expression_precedence_ternary_nested() {
    // Test nested ternary: a ? b ? c : d : e (implicit parentheses)
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));
    let e = Intern::new(Expression::Identifier(Intern::new("e".parse().unwrap())));

    let inner_ternary = Expression::Ternary {
        cond: b,
        then_branch: c,
        else_branch: d,
    };
    let outer_ternary = Expression::Ternary {
        cond: a,
        then_branch: Intern::new(inner_ternary),
        else_branch: e,
    };

    assert_eq!(format!("{}", outer_ternary), "a ? b ? c : d : e");
}

#[test]
fn test_expression_precedence_cast_nested() {
    // Test nested cast: (int)((double)a + b) (implicit parentheses)
    let int_type = Intern::new(
        TypeName::builder()
            .specifiers(
                SpecifierList::builder()
                    .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                    .build(),
            )
            .declarator(None)
            .build(),
    );
    let double_type = Intern::new(
        TypeName::builder()
            .specifiers(
                SpecifierList::builder()
                    .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Double)])
                    .build(),
            )
            .declarator(None)
            .build(),
    );

    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));

    let cast_to_double = Expression::Cast {
        type_name: double_type,
        expr: a,
    };
    let add = Expression::Binary {
        left: Intern::new(cast_to_double),
        op: BinaryOperator::Add,
        right: b,
    };
    let cast_to_int = Expression::Cast {
        type_name: int_type,
        expr: Intern::new(add),
    };

    assert_eq!(format!("{}", cast_to_int), "(int)((double)a + b)");
}

#[test]
fn test_expression_precedence_function_call_complex() {
    // Test function call with complex args: func(a + b, c * d)
    let func = Intern::new(Expression::Identifier(Intern::new("func".parse().unwrap())));
    let a = Intern::new(Expression::Identifier(Intern::new("a".parse().unwrap())));
    let b = Intern::new(Expression::Identifier(Intern::new("b".parse().unwrap())));
    let c = Intern::new(Expression::Identifier(Intern::new("c".parse().unwrap())));
    let d = Intern::new(Expression::Identifier(Intern::new("d".parse().unwrap())));

    let add = Expression::Binary {
        left: a,
        op: BinaryOperator::Add,
        right: b,
    };
    let mul = Expression::Binary {
        left: c,
        op: BinaryOperator::Mul,
        right: d,
    };
    let args = Intern::new(Expression::Comma(vector_sync![add, mul]));
    let call = Expression::Call { func, args };

    assert_eq!(format!("{}", call), "func(a + b, c * d)");
}

#[test]
fn test_expression_precedence_function_pointer_call() {
    // Test function pointer call: (*fn)(1,2,3,4)
    let fn_ptr = Intern::new(Expression::Identifier(Intern::new("fn".parse().unwrap())));
    let deref = Expression::Unary {
        op: UnaryOperator::Dereference,
        arg: fn_ptr,
    };

    let one = Expression::Constant(Constant::Integer(Intern::new("1".to_string())));
    let two = Expression::Constant(Constant::Integer(Intern::new("2".to_string())));
    let three = Expression::Constant(Constant::Integer(Intern::new("3".to_string())));
    let four = Expression::Constant(Constant::Integer(Intern::new("4".to_string())));

    let args = Intern::new(Expression::Comma(vector_sync![one, two, three, four]));
    let call = Expression::Call {
        func: Intern::new(deref),
        args,
    };

    assert_eq!(format!("{}", call), "(*fn)(1, 2, 3, 4)");
}
