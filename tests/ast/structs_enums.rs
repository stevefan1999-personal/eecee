use eecee::ast::*;
use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};
use indoc::indoc;
use internment::Intern;
use rpds::{VectorSync, vector_sync};

#[test]
fn test_enumerator() {
    let enum1 = Enumerator::builder()
        .name(Intern::new("RED".to_string()))
        .value(None)
        .build();
    assert_eq!(enum1.name.as_ref(), "RED");

    let enum2 = Enumerator::builder()
        .name(Intern::new("GREEN".to_string()))
        .value(Some(Intern::new(Expression::Any(Intern::new(
            "1".to_string(),
        )))))
        .build();
    assert_eq!(enum2.name.as_ref(), "GREEN");
}

#[test]
fn test_enum_with_explicit_values() {
    // enum status { OK = 0, ERROR = -1, PENDING = 100 };
    let enum_spec = EnumSpecifier::builder()
        .name(Some(Intern::new("status".to_string())))
        .enumerators(Some(
            VectorSync::new_sync()
                .push_back(
                    Enumerator::builder()
                        .name(Intern::new("OK".to_string()))
                        .value(Some(Intern::new(Expression::Constant(Constant::Integer(
                            Intern::new("0".to_string()),
                        )))))
                        .build(),
                )
                .push_back(
                    Enumerator::builder()
                        .name(Intern::new("ERROR".to_string()))
                        .value(Some(Intern::new(Expression::Unary {
                            op: UnaryOperator::Neg,
                            arg: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
                                "1".to_string(),
                            )))),
                        })))
                        .build(),
                )
                .push_back(
                    Enumerator::builder()
                        .name(Intern::new("PENDING".to_string()))
                        .value(Some(Intern::new(Expression::Constant(Constant::Integer(
                            Intern::new("100".to_string()),
                        )))))
                        .build(),
                ),
        ))
        .build();

    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&enum_spec));
    assert_eq!(
        output,
        indoc! {r#"
                status {
                    OK = 0,
                    ERROR = -1,
                    PENDING = 100
                }"#
        }
    );
}

#[test]
fn test_complex_struct_with_bitfields() {
    // struct packet { unsigned int type:4; unsigned int flags:4; char data[256]; };
    let struct_spec = StructOrUnionSpecifier::builder()
        .name(Some(Intern::new("packet".to_string())))
        .declarations(Some(
            VectorSync::new_sync()
                .push_back(StructDeclaration::Declaration {
                    specifiers: SpecifierList::builder()
                        .specifiers(
                            VectorSync::new_sync()
                                .push_back(Specifier::Type(TypeSpecifier::Unsigned))
                                .push_back(Specifier::Type(TypeSpecifier::Int)),
                        )
                        .build(),
                    declarators: VectorSync::new_sync()
                        .push_back(StructDeclarator::Declarator {
                            declarator: Declarator::builder()
                                .pointer(None)
                                .direct(DirectDeclarator::Identifier(Intern::new(
                                    "type".to_string(),
                                )))
                                .build(),
                            bitfield_width: Some(Intern::new(Expression::Constant(
                                Constant::Integer(Intern::new("4".to_string())),
                            ))),
                        })
                        .push_back(StructDeclarator::Declarator {
                            declarator: Declarator::builder()
                                .pointer(None)
                                .direct(DirectDeclarator::Identifier(Intern::new(
                                    "flags".to_string(),
                                )))
                                .build(),
                            bitfield_width: Some(Intern::new(Expression::Constant(
                                Constant::Integer(Intern::new("4".to_string())),
                            ))),
                        }),
                })
                .push_back(StructDeclaration::Declaration {
                    specifiers: SpecifierList::builder()
                        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Char)])
                        .build(),
                    declarators: vector_sync![StructDeclarator::Declarator {
                        declarator: Declarator::builder()
                            .pointer(None)
                            .direct(DirectDeclarator::Array {
                                declarator: Intern::new(DirectDeclarator::Identifier(Intern::new(
                                    "data".to_string(),
                                ))),
                                qualifiers: VectorSync::new_sync(),
                                size: ArraySize::Expression(Intern::new(Expression::Constant(
                                    Constant::Integer(Intern::new("256".to_string())),
                                ))),
                            })
                            .build(),
                        bitfield_width: None,
                    }],
                }),
        ))
        .build();

    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&struct_spec));
    assert_eq!(
        output,
        indoc! {r#"
                packet
                {
                    unsigned int type : 4;
                    unsigned int flags : 4;
                    char data[256];
                }
            "#}
    );
}

#[test]
fn test_struct_anonymous_union() {
    // Test StructDeclaration::AnonymousStructOrUnion
    let anon_union = StructDeclaration::AnonymousStructOrUnion(
        SpecifierList::builder()
            .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Union(
                StructOrUnionSpecifier::builder()
                    .name(Some(Intern::new("data".to_string())))
                    .declarations(None)
                    .build(),
            ))])
            .build(),
    );

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&anon_union, &mut f).unwrap();
    assert_eq!(buffer, "union data;\n");
}

#[test]
fn test_struct_declarator_bitfield_only() {
    // Test StructDeclarator::Bitfield without declarator
    let bitfield = StructDeclarator::Bitfield {
        width: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
            "8".to_string(),
        )))),
    };
    assert_eq!(format!("{}", bitfield), ": 8");
}

#[test]
fn test_struct_without_name() {
    // Test StructOrUnionSpecifier without name but with declarations
    let struct_spec = StructOrUnionSpecifier::builder()
        .name(None)
        .declarations(Some(vector_sync![StructDeclaration::Declaration {
            specifiers: SpecifierList::builder()
                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                .build(),
            declarators: vector_sync![StructDeclarator::Declarator {
                declarator: Declarator::builder()
                    .pointer(None)
                    .direct(DirectDeclarator::Identifier(Intern::new(
                        "field".to_string()
                    )))
                    .build(),
                bitfield_width: None,
            }],
        }]))
        .build();

    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&struct_spec));
    assert_eq!(output, "\n{\n    int field;\n}\n");
}

#[test]
fn test_enum_without_name() {
    // Test EnumSpecifier without name
    let enum_spec = EnumSpecifier::builder()
        .name(None)
        .enumerators(Some(
            VectorSync::new_sync()
                .push_back(
                    Enumerator::builder()
                        .name(Intern::new("A".to_string()))
                        .value(None)
                        .build(),
                )
                .push_back(
                    Enumerator::builder()
                        .name(Intern::new("B".to_string()))
                        .value(Some(Intern::new(Expression::Constant(Constant::Integer(
                            Intern::new("10".to_string()),
                        )))))
                        .build(),
                ),
        ))
        .build();

    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&enum_spec));
    assert_eq!(output, " {\n    A,\n    B = 10\n}");
}

#[test]
fn test_struct_static_assert() {
    // Test StructDeclaration::StaticAssert in a struct (lines 794-796)
    let struct_with_assert = StructOrUnionSpecifier::builder()
        .name(Some(Intern::new("validated".to_string())))
        .declarations(Some(
            VectorSync::new_sync()
                .push_back(StructDeclaration::Declaration {
                    specifiers: SpecifierList::builder()
                        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                        .build(),
                    declarators: vector_sync![StructDeclarator::Declarator {
                        declarator: Declarator::builder()
                            .pointer(None)
                            .direct(DirectDeclarator::Identifier(Intern::new(
                                "value".to_string()
                            )))
                            .build(),
                        bitfield_width: None,
                    }],
                })
                .push_back(StructDeclaration::StaticAssert(
                    StaticAssertDeclaration::builder()
                        .condition(Intern::new(Expression::Binary {
                            left: Intern::new(Expression::SizeofType(Intern::new(
                                TypeName::builder()
                                    .specifiers(
                                        SpecifierList::builder()
                                            .specifiers(vector_sync![Specifier::Type(
                                                TypeSpecifier::Int
                                            )])
                                            .build(),
                                    )
                                    .declarator(None)
                                    .build(),
                            ))),
                            op: BinaryOperator::Eq,
                            right: Intern::new(Expression::Constant(Constant::Integer(
                                Intern::new("4".to_string()),
                            ))),
                        }))
                        .message(Intern::new("\"size check\"".to_string()))
                        .build(),
                )),
        ))
        .build();

    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&struct_with_assert));
    assert_eq!(
        output,
        "validated\n{\n    int value;\n    _Static_assert(sizeof(int) == 4, \"size check\");\n}\n"
    );
}

#[test]
fn test_struct_declaration_display() {
    // Test StructDeclaration Display trait (lines 858, 861)
    let decl = StructDeclaration::Declaration {
        specifiers: SpecifierList::builder()
            .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
            .build(),
        declarators: vector_sync![StructDeclarator::Declarator {
            declarator: Declarator::builder()
                .pointer(None)
                .direct(DirectDeclarator::Identifier(Intern::new("x".to_string())))
                .build(),
            bitfield_width: None,
        }],
    };

    let output = format!("{}", decl);
    assert_eq!(output, "int x;\n");
}

#[test]
fn test_enum_specifier_display() {
    // Test EnumSpecifier Display trait (lines 867, 870)
    let enum_spec = EnumSpecifier::builder()
        .name(Some(Intern::new("color".to_string())))
        .enumerators(Some(vector_sync![
            Enumerator::builder()
                .name(Intern::new("RED".to_string()))
                .value(None)
                .build()
        ]))
        .build();

    let output = format!("{}", enum_spec);
    assert_eq!(output, "color {\n    RED\n}");
}
