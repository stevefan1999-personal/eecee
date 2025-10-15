// Complex real-world test scenarios that are challenging even for humans
// These tests demonstrate the most intricate aspects of C syntax and AST representation

use eecee::ast::*;
use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};
use internment::Intern;
use rpds::{VectorSync, vector_sync};

#[test]
fn test_function_pointer_returning_function_pointer() {
    // int (*(*complex)(int, char*))(float, double);
    // This declares: complex is a pointer to a function that takes (int, char*)
    // and returns a pointer to a function that takes (float, double) and returns int

    let specs = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();

    // Inner function type: (float, double) -> int
    let inner_params = ParameterTypeList::builder()
        .parameters(
            VectorSync::new_sync()
                .push_back(
                    ParameterDeclaration::builder()
                        .specifiers(
                            SpecifierList::builder()
                                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Float)])
                                .build(),
                        )
                        .declarator(None)
                        .build(),
                )
                .push_back(
                    ParameterDeclaration::builder()
                        .specifiers(
                            SpecifierList::builder()
                                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Double)])
                                .build(),
                        )
                        .declarator(None)
                        .build(),
                ),
        )
        .variadic(false)
        .build();

    // Outer function type: (int, char*) -> (inner function pointer)
    let outer_params = ParameterTypeList::builder()
        .parameters(
            VectorSync::new_sync()
                .push_back(
                    ParameterDeclaration::builder()
                        .specifiers(
                            SpecifierList::builder()
                                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                                .build(),
                        )
                        .declarator(None)
                        .build(),
                )
                .push_back(
                    ParameterDeclaration::builder()
                        .specifiers(
                            SpecifierList::builder()
                                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Char)])
                                .build(),
                        )
                        .declarator(Some(ParameterDeclarator::Abstract(
                            AbstractDeclarator::builder()
                                .pointer(Some(
                                    Pointer::builder()
                                        .qualifiers(VectorSync::new_sync())
                                        .next(None)
                                        .build(),
                                ))
                                .direct(None)
                                .build(),
                        )))
                        .build(),
                ),
        )
        .variadic(false)
        .build();

    // (*complex) - pointer to function
    let inner_ptr_decl = DirectDeclarator::Declarator(Intern::new(
        Declarator::builder()
            .pointer(Some(
                Pointer::builder()
                    .qualifiers(VectorSync::new_sync())
                    .next(None)
                    .build(),
            ))
            .direct(DirectDeclarator::Identifier(Some(Intern::new(
                "complex".parse().unwrap(),
            ))))
            .build(),
    ));

    // (*complex)(int, char*) - the outer function
    let outer_func = DirectDeclarator::Function {
        declarator: Intern::new(inner_ptr_decl),
        params: outer_params,
    };

    // The whole thing wrapped in another pointer and function
    let declarator = Declarator::builder()
        .pointer(Some(
            Pointer::builder()
                .qualifiers(VectorSync::new_sync())
                .next(None)
                .build(),
        ))
        .direct(DirectDeclarator::Function {
            declarator: Intern::new(DirectDeclarator::Declarator(Intern::new(
                Declarator::builder()
                    .pointer(None)
                    .direct(outer_func)
                    .build(),
            ))),
            params: inner_params,
        })
        .build();

    let decl = Declaration::Declaration {
        specifiers: specs,
        declarators: VectorSync::new_sync().push_back(
            InitDeclarator::builder()
                .declarator(declarator)
                .initializer(None)
                .build(),
        ),
    };

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&decl, &mut f).unwrap();

    // This is one of the most complex declarations in C
    assert_eq!(buffer, "int (*(*complex)(int, char *))(float, double);\n");
}

#[test]
fn test_deeply_nested_designated_initializers() {
    // Complex nested struct initialization:
    // struct config cfg = {
    //     .network = {
    //         .servers[0] = { .host = "localhost", .port = 8080 },
    //         .servers[1] = { .host = "backup", .port = 8081 }
    //     },
    //     .flags = { [0] = 1, [2] = 1, [7] = 1 }
    // };

    // Build innermost server struct initializers first
    let server0_init = Initializer::List {
        items: VectorSync::new_sync()
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "host".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::StringLiteral(StringLiteral::String(Intern::new(
                            "localhost".to_string(),
                        ))),
                    ))))
                    .build(),
            )
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "port".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::Constant(Constant::Integer(Intern::new("8080".to_string()))),
                    ))))
                    .build(),
            ),
        trailing_comma: false,
    };

    let server1_init = Initializer::List {
        items: VectorSync::new_sync()
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "host".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::StringLiteral(StringLiteral::String(Intern::new(
                            "backup".to_string(),
                        ))),
                    ))))
                    .build(),
            )
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "port".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::Constant(Constant::Integer(Intern::new("8081".to_string()))),
                    ))))
                    .build(),
            ),
        trailing_comma: false,
    };

    // Build network.servers array initializer
    let network_init = Initializer::List {
        items: VectorSync::new_sync()
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(
                                VectorSync::new_sync()
                                    .push_back(Designator::Field(Intern::new(
                                        "servers".to_string(),
                                    )))
                                    .push_back(Designator::Index(Intern::new(
                                        Expression::Constant(Constant::Integer(Intern::new(
                                            "0".to_string(),
                                        ))),
                                    ))),
                            )
                            .build(),
                    ))
                    .initializer(Intern::new(server0_init))
                    .build(),
            )
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(
                                VectorSync::new_sync()
                                    .push_back(Designator::Field(Intern::new(
                                        "servers".to_string(),
                                    )))
                                    .push_back(Designator::Index(Intern::new(
                                        Expression::Constant(Constant::Integer(Intern::new(
                                            "1".to_string(),
                                        ))),
                                    ))),
                            )
                            .build(),
                    ))
                    .initializer(Intern::new(server1_init))
                    .build(),
            ),
        trailing_comma: false,
    };

    // Build flags array initializer
    let flags_init = Initializer::List {
        items: VectorSync::new_sync()
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Index(Intern::new(
                                Expression::Constant(Constant::Integer(Intern::new(
                                    "0".to_string()
                                ))),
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
                            .designators(vector_sync![Designator::Index(Intern::new(
                                Expression::Constant(Constant::Integer(Intern::new(
                                    "2".to_string()
                                ))),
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
                            .designators(vector_sync![Designator::Index(Intern::new(
                                Expression::Constant(Constant::Integer(Intern::new(
                                    "7".to_string()
                                ))),
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::Constant(Constant::Integer(Intern::new("1".to_string()))),
                    ))))
                    .build(),
            ),
        trailing_comma: false,
    };

    // Build the final top-level initializer
    let init = Initializer::List {
        items: VectorSync::new_sync()
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "network".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(network_init))
                    .build(),
            )
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "flags".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(flags_init))
                    .build(),
            ),
        trailing_comma: false,
    };

    let output = format!("{}", init);
    assert_eq!(
        output,
        r#"{ .network = { .servers[0] = { .host = "localhost", .port = 8080 }, .servers[1] = { .host = "backup", .port = 8081 } }, .flags = { [0] = 1, [2] = 1, [7] = 1 } }"#
    );
}

#[test]
fn test_duffs_device() {
    // The infamous Duff's Device - a highly optimized loop unrolling technique
    // This is one of the most mind-bending legal C constructs
    //
    // void send(short *to, short *from, int count) {
    //     int n = (count + 7) / 8;
    //     switch (count % 8) {
    //         case 0: do { *to++ = *from++;
    //         case 7:      *to++ = *from++;
    //         case 6:      *to++ = *from++;
    //         case 5:      *to++ = *from++;
    //         case 4:      *to++ = *from++;
    //         case 3:      *to++ = *from++;
    //         case 2:      *to++ = *from++;
    //         case 1:      *to++ = *from++;
    //                 } while (--n > 0);
    //     }
    // }

    let specs = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Void)])
        .build();

    let params = ParameterTypeList::builder()
        .parameters(
            VectorSync::new_sync()
                .push_back(
                    ParameterDeclaration::builder()
                        .specifiers(
                            SpecifierList::builder()
                                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Short)])
                                .build(),
                        )
                        .declarator(Some(ParameterDeclarator::Declarator(
                            Declarator::builder()
                                .pointer(Some(
                                    Pointer::builder()
                                        .qualifiers(VectorSync::new_sync())
                                        .next(None)
                                        .build(),
                                ))
                                .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                    "to".parse().unwrap(),
                                ))))
                                .build(),
                        )))
                        .build(),
                )
                .push_back(
                    ParameterDeclaration::builder()
                        .specifiers(
                            SpecifierList::builder()
                                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Short)])
                                .build(),
                        )
                        .declarator(Some(ParameterDeclarator::Declarator(
                            Declarator::builder()
                                .pointer(Some(
                                    Pointer::builder()
                                        .qualifiers(VectorSync::new_sync())
                                        .next(None)
                                        .build(),
                                ))
                                .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                    "from".parse().unwrap(),
                                ))))
                                .build(),
                        )))
                        .build(),
                )
                .push_back(
                    ParameterDeclaration::builder()
                        .specifiers(
                            SpecifierList::builder()
                                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                                .build(),
                        )
                        .declarator(Some(ParameterDeclarator::Declarator(
                            Declarator::builder()
                                .pointer(None)
                                .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                    "count".parse().unwrap(),
                                ))))
                                .build(),
                        )))
                        .build(),
                ),
        )
        .variadic(false)
        .build();

    // Create the assignment statement: *to++ = *from++;
    let create_assignment = || {
        Statement::Expression(Expression::Binary {
            left: Intern::new(Expression::Unary {
                op: UnaryOperator::Dereference,
                arg: Intern::new(Expression::Unary {
                    op: UnaryOperator::Inc { post: true },
                    arg: Intern::new(Expression::Identifier(Intern::new("to".parse().unwrap()))),
                }),
            }),
            op: BinaryOperator::Assign,
            right: Intern::new(Expression::Unary {
                op: UnaryOperator::Dereference,
                arg: Intern::new(Expression::Unary {
                    op: UnaryOperator::Inc { post: true },
                    arg: Intern::new(Expression::Identifier(Intern::new("from".parse().unwrap()))),
                }),
            }),
        })
    };

    // Build the do-while with all case statements
    let do_while_body = Statement::DoWhile {
        body: Intern::new(Statement::Compound(
            CompoundStatement::builder()
                .declarations(VectorSync::new_sync())
                .statements(
                    VectorSync::new_sync()
                        .push_back(create_assignment())
                        .push_back(Statement::Case {
                            expr: Expression::Constant(Constant::Integer(Intern::new(
                                "7".to_string(),
                            ))),
                            stmt: Intern::new(create_assignment()),
                        })
                        .push_back(Statement::Case {
                            expr: Expression::Constant(Constant::Integer(Intern::new(
                                "6".to_string(),
                            ))),
                            stmt: Intern::new(create_assignment()),
                        })
                        .push_back(Statement::Case {
                            expr: Expression::Constant(Constant::Integer(Intern::new(
                                "5".to_string(),
                            ))),
                            stmt: Intern::new(create_assignment()),
                        })
                        .push_back(Statement::Case {
                            expr: Expression::Constant(Constant::Integer(Intern::new(
                                "4".to_string(),
                            ))),
                            stmt: Intern::new(create_assignment()),
                        })
                        .push_back(Statement::Case {
                            expr: Expression::Constant(Constant::Integer(Intern::new(
                                "3".to_string(),
                            ))),
                            stmt: Intern::new(create_assignment()),
                        })
                        .push_back(Statement::Case {
                            expr: Expression::Constant(Constant::Integer(Intern::new(
                                "2".to_string(),
                            ))),
                            stmt: Intern::new(create_assignment()),
                        })
                        .push_back(Statement::Case {
                            expr: Expression::Constant(Constant::Integer(Intern::new(
                                "1".to_string(),
                            ))),
                            stmt: Intern::new(create_assignment()),
                        }),
                )
                .build(),
        )),
        cond: Expression::Binary {
            left: Intern::new(Expression::Unary {
                op: UnaryOperator::Dec { post: false },
                arg: Intern::new(Expression::Identifier(Intern::new("n".parse().unwrap()))),
            }),
            op: BinaryOperator::Gt,
            right: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
                "0".to_string(),
            )))),
        },
    };

    let switch_body = Statement::Compound(
        CompoundStatement::builder()
            .declarations(VectorSync::new_sync())
            .statements(VectorSync::new_sync().push_back(Statement::Case {
                expr: Expression::Constant(Constant::Integer(Intern::new("0".to_string()))),
                stmt: Intern::new(do_while_body),
            }))
            .build(),
    );

    let func_def = FunctionDefinition::builder()
        .specifiers(specs)
        .declarator(
            Declarator::builder()
                .pointer(None)
                .direct(DirectDeclarator::Function {
                    declarator: Intern::new(DirectDeclarator::Identifier(Some(Intern::new(
                        "send".parse().unwrap(),
                    )))),
                    params,
                })
                .build(),
        )
        .declarations(VectorSync::new_sync())
        .body(
            CompoundStatement::builder()
                .declarations(vector_sync![Declaration::Declaration {
                    specifiers: SpecifierList::builder()
                        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                        .build(),
                    declarators: VectorSync::new_sync().push_back(
                        InitDeclarator::builder()
                            .declarator(
                                Declarator::builder()
                                    .pointer(None)
                                    .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                        "n".parse().unwrap()
                                    ))))
                                    .build()
                            )
                            .initializer(Some(Initializer::Expression(Intern::new(
                                Expression::Binary {
                                    left: Intern::new(Expression::Factor(Intern::new(
                                        Expression::Binary {
                                            left: Intern::new(Expression::Identifier(Intern::new(
                                                "count".parse().unwrap(),
                                            ))),
                                            op: BinaryOperator::Add,
                                            right: Intern::new(Expression::Constant(
                                                Constant::Integer(Intern::new("7".to_string())),
                                            )),
                                        },
                                    ))),
                                    op: BinaryOperator::Div,
                                    right: Intern::new(Expression::Constant(Constant::Integer(
                                        Intern::new("8".to_string()),
                                    ))),
                                },
                            ))))
                            .build()
                    ),
                }])
                .statements(VectorSync::new_sync().push_back(Statement::Switch {
                    cond: Expression::Binary {
                        left: Intern::new(Expression::Identifier(Intern::new(
                            "count".parse().unwrap(),
                        ))),
                        op: BinaryOperator::Mod,
                        right: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
                            "8".to_string(),
                        )))),
                    },
                    body: Intern::new(switch_body),
                }))
                .build(),
        )
        .build();

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&func_def, &mut f).unwrap();

    // Exact match for the complete Duff's Device implementation
    // Note: The magic of Duff's Device is that case labels appear INSIDE the do-while loop
    let expected = "void send(short *to, short *from, int count)
{
    int n = (count + 7) / 8;
    switch (count % 8)
    {
        case 0: do {
            *to++ = *from++;
            case 7: *to++ = *from++;
            case 6: *to++ = *from++;
            case 5: *to++ = *from++;
            case 4: *to++ = *from++;
            case 3: *to++ = *from++;
            case 2: *to++ = *from++;
            case 1: *to++ = *from++;
        }
        while (--n > 0);
    }
}
";
    assert_eq!(buffer, expected);
}

#[test]
fn test_extremely_nested_ternary_expressions() {
    // Formatted output: (a > b ? c < d ? e : f : g == h ? i : j != k ? l : m) + n
    // Logical structure: ((a > b) ? (c < d ? e : f) : (g == h ? i : (j != k ? l : m))) + n
    // This tests deeply nested ternary operators which are notoriously hard to read.
    // The formatted output uses C's operator precedence; most parentheses are omitted.
    const EXPECTED_OUTPUT: &str = "(a > b ? c < d ? e : f : g == h ? i : j != k ? l : m) + n";

    // Helper function to create identifier expressions more concisely
    let id = |name: &str| -> Intern<Expression> {
        Intern::new(Expression::Identifier(Intern::new(name.parse().unwrap())))
    };

    // Helper function to create binary expressions
    let binary = |left: Intern<Expression>,
                  op: BinaryOperator,
                  right: Intern<Expression>|
     -> Expression { Expression::Binary { left, op, right } };

    // Helper function to create ternary expressions
    let ternary = |cond: Expression,
                   then_branch: Intern<Expression>,
                   else_branch: Intern<Expression>|
     -> Expression {
        Expression::Ternary {
            cond: Intern::new(cond),
            then_branch,
            else_branch,
        }
    };

    // Create all identifier variables in a single tuple destructuring
    let (a, b, c, d, e, f, g, h, i, j, k, l, m, n) = (
        id("a"),
        id("b"),
        id("c"),
        id("d"),
        id("e"),
        id("f"),
        id("g"),
        id("h"),
        id("i"),
        id("j"),
        id("k"),
        id("l"),
        id("m"),
        id("n"),
    );

    // Build the expression from innermost to outermost for clarity

    // Innermost left ternary: c < d ? e : f
    let left_inner = ternary(binary(c, BinaryOperator::Lt, d), e, f);

    // Innermost right ternary: j != k ? l : m
    let right_inner = ternary(binary(j, BinaryOperator::Ne, k), l, m);

    // Middle level right: g == h ? i : (j != k ? l : m)
    let middle_right = ternary(
        binary(g, BinaryOperator::Eq, h),
        i,
        Intern::new(right_inner),
    );

    // Outer ternary: (a > b) ? (c < d ? e : f) : (g == h ? i : (j != k ? l : m))
    let outer = ternary(
        binary(a, BinaryOperator::Gt, b),
        Intern::new(left_inner),
        Intern::new(middle_right),
    );

    // Wrap in parentheses (Factor) and add n
    let final_expr = binary(
        Intern::new(Expression::Factor(Intern::new(outer))),
        BinaryOperator::Add,
        n,
    );

    // Verify the expression formats correctly with improved error message
    let output = format!("{}", final_expr);
    assert_eq!(
        output, EXPECTED_OUTPUT,
        "Expression formatting mismatch:\n  Expected: {}\n  Got:      {}",
        EXPECTED_OUTPUT, output
    );
}

#[test]
fn test_pointer_arithmetic_with_casts_and_dereferencing() {
    // *(int*)((char*)ptr + offset * sizeof(struct data)) = value;
    // This combines: casting, pointer arithmetic, dereferencing, sizeof, and struct references

    let expr = Expression::Binary {
        left: Intern::new(Expression::Unary {
            op: UnaryOperator::Dereference,
            arg: Intern::new(Expression::Cast {
                type_name: Intern::new(
                    TypeName::builder()
                        .specifiers(
                            SpecifierList::builder()
                                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                                .build(),
                        )
                        .declarator(Some(
                            AbstractDeclarator::builder()
                                .pointer(Some(
                                    Pointer::builder()
                                        .qualifiers(VectorSync::new_sync())
                                        .next(None)
                                        .build(),
                                ))
                                .direct(None)
                                .build(),
                        ))
                        .build(),
                ),
                expr: Intern::new(Expression::Factor(Intern::new(Expression::Binary {
                    left: Intern::new(Expression::Cast {
                        type_name: Intern::new(
                            TypeName::builder()
                                .specifiers(
                                    SpecifierList::builder()
                                        .specifiers(vector_sync![Specifier::Type(
                                            TypeSpecifier::Char
                                        )])
                                        .build(),
                                )
                                .declarator(Some(
                                    AbstractDeclarator::builder()
                                        .pointer(Some(
                                            Pointer::builder()
                                                .qualifiers(VectorSync::new_sync())
                                                .next(None)
                                                .build(),
                                        ))
                                        .direct(None)
                                        .build(),
                                ))
                                .build(),
                        ),
                        expr: Intern::new(Expression::Identifier(Intern::new(
                            "ptr".parse().unwrap(),
                        ))),
                    }),
                    op: BinaryOperator::Add,
                    right: Intern::new(Expression::Binary {
                        left: Intern::new(Expression::Identifier(Intern::new(
                            "offset".parse().unwrap(),
                        ))),
                        op: BinaryOperator::Mul,
                        right: Intern::new(Expression::SizeofType(Intern::new(
                            TypeName::builder()
                                .specifiers(
                                    SpecifierList::builder()
                                        .specifiers(vector_sync![Specifier::Type(
                                            TypeSpecifier::Struct(
                                                StructOrUnionSpecifier::builder()
                                                    .name(Some(Intern::new(
                                                        "data".parse().unwrap()
                                                    )))
                                                    .declarations(None)
                                                    .build(),
                                            )
                                        )])
                                        .build(),
                                )
                                .declarator(None)
                                .build(),
                        ))),
                    }),
                }))),
            }),
        }),
        op: BinaryOperator::Assign,
        right: Intern::new(Expression::Identifier(Intern::new(
            "value".parse().unwrap(),
        ))),
    };

    assert_eq!(
        format!("{}", expr),
        "*(int *)((char *)ptr + offset * sizeof(struct data)) = value"
    );
}
