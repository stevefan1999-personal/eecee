use eecee::ast::*;
use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};
use indoc::indoc;
use internment::Intern;
use rpds::vector_sync;

#[test]
fn test_translation_unit() {
    let direct = DirectDeclarator::Identifier(Some(Intern::new("x".parse().unwrap())));
    let declarator = Declarator::builder().pointer(None).direct(direct).build();

    let init_decl = InitDeclarator::builder()
        .declarator(declarator)
        .initializer(None)
        .build();

    let decl = Declaration::Declaration {
        specifiers: vector_sync![Specifier::Type(TypeSpecifier::Int)].into(),
        declarators: vector_sync![init_decl],
    };

    let ext_decl = ExternalDeclaration::Declaration(decl);
    let tu = TranslationUnit::builder()
        .declarations(vector_sync![ext_decl])
        .build();

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&tu, &mut f).unwrap();
    assert_eq!(buffer, "int x;\n");
}

#[test]
fn test_complete_translation_unit() {
    // typedef struct { int x, y; } Point;
    // static const int MAX = 100;
    // int add(int a, int b) { return a + b; }

    let typedef_decl = Declaration::Declaration {
        specifiers: vector_sync![
            Specifier::StorageClass(StorageClassSpecifier::Typedef),
            Specifier::Type(TypeSpecifier::Struct(
                StructOrUnionSpecifier::builder()
                    .name(None)
                    .declarations(Some(vector_sync![StructDeclaration::Declaration {
                        specifiers: vector_sync![Specifier::Type(TypeSpecifier::Int)].into(),
                        declarators: vector_sync![
                            StructDeclarator::Declarator {
                                declarator: Declarator::builder()
                                    .pointer(None)
                                    .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                        "x".parse().unwrap(),
                                    ))))
                                    .build(),
                                bitfield_width: None,
                            },
                            StructDeclarator::Declarator {
                                declarator: Declarator::builder()
                                    .pointer(None)
                                    .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                        "y".parse().unwrap(),
                                    ))))
                                    .build(),
                                bitfield_width: None,
                            }
                        ]
                    }]))
                    .build(),
            ))
        ]
        .into(),
        declarators: vector_sync![
            InitDeclarator::builder()
                .declarator(
                    Declarator::builder()
                        .pointer(None)
                        .direct(DirectDeclarator::Identifier(Some(Intern::new(
                            "Point".parse().unwrap()
                        ))))
                        .build()
                )
                .initializer(None)
                .build()
        ],
    };

    let const_decl = Declaration::Declaration {
        specifiers: vector_sync![
            Specifier::StorageClass(StorageClassSpecifier::Static),
            Specifier::TypeQualifier(TypeQualifier::Const),
            Specifier::Type(TypeSpecifier::Int)
        ]
        .into(),
        declarators: vector_sync![
            InitDeclarator::builder()
                .declarator(
                    Declarator::builder()
                        .pointer(None)
                        .direct(DirectDeclarator::Identifier(Some(Intern::new(
                            "MAX".parse().unwrap()
                        ))))
                        .build()
                )
                .initializer(Some(Initializer::Expression(Intern::new(
                    Expression::Constant(Constant::Integer(Intern::new("100".to_string())),)
                ))))
                .build()
        ],
    };

    let func_def = FunctionDefinition::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)].into())
        .declarator(
            Declarator::builder()
                .pointer(None)
                .direct(DirectDeclarator::Function {
                    declarator: Intern::new(DirectDeclarator::Identifier(Some(Intern::new(
                        "add".parse().unwrap(),
                    )))),
                    params: ParameterTypeList::builder()
                        .parameters(vector_sync![
                            ParameterDeclaration::builder()
                                .specifiers(
                                    vector_sync![Specifier::Type(TypeSpecifier::Int)].into(),
                                )
                                .declarator(Some(ParameterDeclarator::Declarator(
                                    Declarator::builder()
                                        .pointer(None)
                                        .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                            "a".parse().unwrap()
                                        ),)))
                                        .build(),
                                )))
                                .build(),
                            ParameterDeclaration::builder()
                                .specifiers(
                                    vector_sync![Specifier::Type(TypeSpecifier::Int)].into(),
                                )
                                .declarator(Some(ParameterDeclarator::Declarator(
                                    Declarator::builder()
                                        .pointer(None)
                                        .direct(DirectDeclarator::Identifier(Some(Intern::new(
                                            "b".parse().unwrap()
                                        ),)))
                                        .build(),
                                )))
                                .build()
                        ])
                        .variadic(false)
                        .build(),
                })
                .build(),
        )
        .declarations(vector_sync![])
        .body(
            CompoundStatement::builder()
                .declarations(vector_sync![])
                .statements(vector_sync![Statement::Return {
                    value: Some(Expression::Binary {
                        left: Intern::new(Expression::Identifier(Intern::new(
                            "a".parse().unwrap()
                        ))),
                        op: BinaryOperator::Add,
                        right: Intern::new(Expression::Identifier(Intern::new(
                            "b".parse().unwrap()
                        ))),
                    }),
                }])
                .build(),
        )
        .build();

    let tu = TranslationUnit::builder()
        .declarations(vector_sync![
            ExternalDeclaration::Declaration(typedef_decl),
            ExternalDeclaration::Declaration(const_decl),
            ExternalDeclaration::Function(func_def)
        ])
        .build();

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&tu, &mut f).unwrap();

    assert_eq!(
        buffer,
        indoc! {r#"
                typedef struct 
                {
                    int x;
                    int y;
                } Point;
                static const int MAX = 100;
                int add(int a, int b)
                {
                    return a + b;
                }
            "#}
    );
}
