// Complex real-world test scenarios that are challenging even for humans
// These tests demonstrate the most intricate aspects of C syntax and AST representation

use eecee::ast::*;
use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};
use internment::Intern;

#[test]
fn test_function_pointer_returning_function_pointer() {
    // int (*(*complex)(int, char*))(float, double);
    // This declares: complex is a pointer to a function that takes (int, char*)
    // and returns a pointer to a function that takes (float, double) and returns int

    let specs = SpecifierList {
        specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
    };

    // Inner function type: (float, double) -> int
    let inner_params = ParameterTypeList {
        parameters: vec![
            ParameterDeclaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Float)],
                },
                declarator: None,
            },
            ParameterDeclaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Double)],
                },
                declarator: None,
            },
        ],
        variadic: false,
    };

    // Outer function type: (int, char*) -> (inner function pointer)
    let outer_params = ParameterTypeList {
        parameters: vec![
            ParameterDeclaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                },
                declarator: None,
            },
            ParameterDeclaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Char)],
                },
                declarator: Some(ParameterDeclarator::Declarator(Declarator {
                    pointer: Some(Pointer {
                        qualifiers: vec![],
                        next: None,
                    }),
                    direct: DirectDeclarator::Identifier(Intern::new("".to_string())),
                })),
            },
        ],
        variadic: false,
    };

    // (*complex) - pointer to function
    let inner_ptr_decl = DirectDeclarator::Declarator(Intern::new(Declarator {
        pointer: Some(Pointer {
            qualifiers: vec![],
            next: None,
        }),
        direct: DirectDeclarator::Identifier(Intern::new("complex".to_string())),
    }));

    // (*complex)(int, char*) - the outer function
    let outer_func = DirectDeclarator::Function {
        declarator: Intern::new(inner_ptr_decl),
        params: outer_params,
    };

    // The whole thing wrapped in another pointer and function
    let declarator = Declarator {
        pointer: Some(Pointer {
            qualifiers: vec![],
            next: None,
        }),
        direct: DirectDeclarator::Function {
            declarator: Intern::new(DirectDeclarator::Declarator(Intern::new(Declarator {
                pointer: None,
                direct: outer_func,
            }))),
            params: inner_params,
        },
    };

    let decl = Declaration::Declaration {
        specifiers: specs,
        declarators: vec![InitDeclarator {
            declarator,
            initializer: None,
        }],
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

    let init = Initializer::List {
        items: vec![
            // .network = { ... }
            DesignatedInitializer {
                designation: Some(Designation {
                    designators: vec![Designator::Field(Intern::new("network".to_string()))],
                }),
                initializer: Intern::new(Initializer::List {
                    items: vec![
                        // .servers[0] = { .host = "localhost", .port = 8080 }
                        DesignatedInitializer {
                            designation: Some(Designation {
                                designators: vec![
                                    Designator::Field(Intern::new("servers".to_string())),
                                    Designator::Index(Intern::new(Expression::Constant(
                                        Constant::Integer(Intern::new("0".to_string())),
                                    ))),
                                ],
                            }),
                            initializer: Intern::new(Initializer::List {
                                items: vec![
                                    DesignatedInitializer {
                                        designation: Some(Designation {
                                            designators: vec![Designator::Field(Intern::new(
                                                "host".to_string(),
                                            ))],
                                        }),
                                        initializer: Intern::new(Initializer::Expression(
                                            Intern::new(Expression::StringLiteral(
                                                StringLiteral::String(Intern::new(
                                                    "localhost".to_string(),
                                                )),
                                            )),
                                        )),
                                    },
                                    DesignatedInitializer {
                                        designation: Some(Designation {
                                            designators: vec![Designator::Field(Intern::new(
                                                "port".to_string(),
                                            ))],
                                        }),
                                        initializer: Intern::new(Initializer::Expression(
                                            Intern::new(Expression::Constant(Constant::Integer(
                                                Intern::new("8080".to_string()),
                                            ))),
                                        )),
                                    },
                                ],
                                trailing_comma: false,
                            }),
                        },
                        // .servers[1] = { .host = "backup", .port = 8081 }
                        DesignatedInitializer {
                            designation: Some(Designation {
                                designators: vec![
                                    Designator::Field(Intern::new("servers".to_string())),
                                    Designator::Index(Intern::new(Expression::Constant(
                                        Constant::Integer(Intern::new("1".to_string())),
                                    ))),
                                ],
                            }),
                            initializer: Intern::new(Initializer::List {
                                items: vec![
                                    DesignatedInitializer {
                                        designation: Some(Designation {
                                            designators: vec![Designator::Field(Intern::new(
                                                "host".to_string(),
                                            ))],
                                        }),
                                        initializer: Intern::new(Initializer::Expression(
                                            Intern::new(Expression::StringLiteral(
                                                StringLiteral::String(Intern::new(
                                                    "backup".to_string(),
                                                )),
                                            )),
                                        )),
                                    },
                                    DesignatedInitializer {
                                        designation: Some(Designation {
                                            designators: vec![Designator::Field(Intern::new(
                                                "port".to_string(),
                                            ))],
                                        }),
                                        initializer: Intern::new(Initializer::Expression(
                                            Intern::new(Expression::Constant(Constant::Integer(
                                                Intern::new("8081".to_string()),
                                            ))),
                                        )),
                                    },
                                ],
                                trailing_comma: false,
                            }),
                        },
                    ],
                    trailing_comma: false,
                }),
            },
            // .flags = { [0] = 1, [2] = 1, [7] = 1 }
            DesignatedInitializer {
                designation: Some(Designation {
                    designators: vec![Designator::Field(Intern::new("flags".to_string()))],
                }),
                initializer: Intern::new(Initializer::List {
                    items: vec![
                        DesignatedInitializer {
                            designation: Some(Designation {
                                designators: vec![Designator::Index(Intern::new(
                                    Expression::Constant(Constant::Integer(Intern::new(
                                        "0".to_string(),
                                    ))),
                                ))],
                            }),
                            initializer: Intern::new(Initializer::Expression(Intern::new(
                                Expression::Constant(Constant::Integer(Intern::new(
                                    "1".to_string(),
                                ))),
                            ))),
                        },
                        DesignatedInitializer {
                            designation: Some(Designation {
                                designators: vec![Designator::Index(Intern::new(
                                    Expression::Constant(Constant::Integer(Intern::new(
                                        "2".to_string(),
                                    ))),
                                ))],
                            }),
                            initializer: Intern::new(Initializer::Expression(Intern::new(
                                Expression::Constant(Constant::Integer(Intern::new(
                                    "1".to_string(),
                                ))),
                            ))),
                        },
                        DesignatedInitializer {
                            designation: Some(Designation {
                                designators: vec![Designator::Index(Intern::new(
                                    Expression::Constant(Constant::Integer(Intern::new(
                                        "7".to_string(),
                                    ))),
                                ))],
                            }),
                            initializer: Intern::new(Initializer::Expression(Intern::new(
                                Expression::Constant(Constant::Integer(Intern::new(
                                    "1".to_string(),
                                ))),
                            ))),
                        },
                    ],
                    trailing_comma: false,
                }),
            },
        ],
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

    let specs = SpecifierList {
        specifiers: vec![Specifier::Type(TypeSpecifier::Void)],
    };

    let params = ParameterTypeList {
        parameters: vec![
            ParameterDeclaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Short)],
                },
                declarator: Some(ParameterDeclarator::Declarator(Declarator {
                    pointer: Some(Pointer {
                        qualifiers: vec![],
                        next: None,
                    }),
                    direct: DirectDeclarator::Identifier(Intern::new("to".to_string())),
                })),
            },
            ParameterDeclaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Short)],
                },
                declarator: Some(ParameterDeclarator::Declarator(Declarator {
                    pointer: Some(Pointer {
                        qualifiers: vec![],
                        next: None,
                    }),
                    direct: DirectDeclarator::Identifier(Intern::new("from".to_string())),
                })),
            },
            ParameterDeclaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                },
                declarator: Some(ParameterDeclarator::Declarator(Declarator {
                    pointer: None,
                    direct: DirectDeclarator::Identifier(Intern::new("count".to_string())),
                })),
            },
        ],
        variadic: false,
    };

    // Create the assignment statement: *to++ = *from++;
    let create_assignment = || {
        Statement::Expression(Expression::Binary {
            left: Intern::new(Expression::Unary {
                op: UnaryOperator::Dereference,
                arg: Intern::new(Expression::Unary {
                    op: UnaryOperator::Inc { post: true },
                    arg: Intern::new(Expression::Identifier(Intern::new("to".to_string()))),
                }),
            }),
            op: BinaryOperator::Assign,
            right: Intern::new(Expression::Unary {
                op: UnaryOperator::Dereference,
                arg: Intern::new(Expression::Unary {
                    op: UnaryOperator::Inc { post: true },
                    arg: Intern::new(Expression::Identifier(Intern::new("from".to_string()))),
                }),
            }),
        })
    };

    // Build the do-while with all case statements
    let do_while_body = Statement::DoWhile {
        body: Intern::new(Statement::Compound(CompoundStatement {
            declarations: vec![],
            statements: vec![
                create_assignment(),
                Statement::Case {
                    expr: Expression::Constant(Constant::Integer(Intern::new("7".to_string()))),
                    stmt: Intern::new(create_assignment()),
                },
                Statement::Case {
                    expr: Expression::Constant(Constant::Integer(Intern::new("6".to_string()))),
                    stmt: Intern::new(create_assignment()),
                },
                Statement::Case {
                    expr: Expression::Constant(Constant::Integer(Intern::new("5".to_string()))),
                    stmt: Intern::new(create_assignment()),
                },
                Statement::Case {
                    expr: Expression::Constant(Constant::Integer(Intern::new("4".to_string()))),
                    stmt: Intern::new(create_assignment()),
                },
                Statement::Case {
                    expr: Expression::Constant(Constant::Integer(Intern::new("3".to_string()))),
                    stmt: Intern::new(create_assignment()),
                },
                Statement::Case {
                    expr: Expression::Constant(Constant::Integer(Intern::new("2".to_string()))),
                    stmt: Intern::new(create_assignment()),
                },
                Statement::Case {
                    expr: Expression::Constant(Constant::Integer(Intern::new("1".to_string()))),
                    stmt: Intern::new(create_assignment()),
                },
            ],
        })),
        cond: Expression::Binary {
            left: Intern::new(Expression::Unary {
                op: UnaryOperator::Dec { post: false },
                arg: Intern::new(Expression::Identifier(Intern::new("n".to_string()))),
            }),
            op: BinaryOperator::Gt,
            right: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
                "0".to_string(),
            )))),
        },
    };

    let switch_body = Statement::Compound(CompoundStatement {
        declarations: vec![],
        statements: vec![Statement::Case {
            expr: Expression::Constant(Constant::Integer(Intern::new("0".to_string()))),
            stmt: Intern::new(do_while_body),
        }],
    });

    let func_def = FunctionDefinition {
        specifiers: specs,
        declarator: Declarator {
            pointer: None,
            direct: DirectDeclarator::Function {
                declarator: Intern::new(DirectDeclarator::Identifier(Intern::new(
                    "send".to_string(),
                ))),
                params,
            },
        },
        declarations: vec![],
        body: CompoundStatement {
            declarations: vec![
                // int n = (count + 7) / 8;
                Declaration::Declaration {
                    specifiers: SpecifierList {
                        specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                    },
                    declarators: vec![InitDeclarator {
                        declarator: Declarator {
                            pointer: None,
                            direct: DirectDeclarator::Identifier(Intern::new("n".to_string())),
                        },
                        initializer: Some(Initializer::Expression(Intern::new(
                            Expression::Binary {
                                left: Intern::new(Expression::Factor(Intern::new(
                                    Expression::Binary {
                                        left: Intern::new(Expression::Identifier(Intern::new(
                                            "count".to_string(),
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
                        ))),
                    }],
                },
            ],
            statements: vec![Statement::Switch {
                cond: Expression::Binary {
                    left: Intern::new(Expression::Identifier(Intern::new("count".to_string()))),
                    op: BinaryOperator::Mod,
                    right: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
                        "8".to_string(),
                    )))),
                },
                body: Intern::new(switch_body),
            }],
        },
    };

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
        Intern::new(Expression::Identifier(Intern::new(name.to_string())))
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
                type_name: Intern::new(TypeName {
                    specifiers: SpecifierList {
                        specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                    },
                    declarator: Some(AbstractDeclarator {
                        pointer: Some(Pointer {
                            qualifiers: vec![],
                            next: None,
                        }),
                        direct: None,
                    }),
                }),
                expr: Intern::new(Expression::Factor(Intern::new(Expression::Binary {
                    left: Intern::new(Expression::Cast {
                        type_name: Intern::new(TypeName {
                            specifiers: SpecifierList {
                                specifiers: vec![Specifier::Type(TypeSpecifier::Char)],
                            },
                            declarator: Some(AbstractDeclarator {
                                pointer: Some(Pointer {
                                    qualifiers: vec![],
                                    next: None,
                                }),
                                direct: None,
                            }),
                        }),
                        expr: Intern::new(Expression::Identifier(Intern::new("ptr".to_string()))),
                    }),
                    op: BinaryOperator::Add,
                    right: Intern::new(Expression::Binary {
                        left: Intern::new(Expression::Identifier(Intern::new(
                            "offset".to_string(),
                        ))),
                        op: BinaryOperator::Mul,
                        right: Intern::new(Expression::SizeofType(Intern::new(TypeName {
                            specifiers: SpecifierList {
                                specifiers: vec![Specifier::Type(TypeSpecifier::Struct(
                                    StructOrUnionSpecifier {
                                        name: Some(Intern::new("data".to_string())),
                                        declarations: None,
                                    },
                                ))],
                            },
                            declarator: None,
                        }))),
                    }),
                }))),
            }),
        }),
        op: BinaryOperator::Assign,
        right: Intern::new(Expression::Identifier(Intern::new("value".to_string()))),
    };

    assert_eq!(
        format!("{}", expr),
        "*(int *)((char *)ptr + offset * sizeof(struct data)) = value"
    );
}
