use eecee::ast::*;
use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};
use indoc::indoc;
use internment::Intern;
use rpds::{VectorSync, vector_sync};

#[test]
fn test_translation_unit() {
    let specs = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();

    let direct = DirectDeclarator::Identifier(Some(Intern::new("x".parse().unwrap())));
    let declarator = Declarator::builder().pointer(None).direct(direct).build();

    let init_decl = InitDeclarator::builder()
        .declarator(declarator)
        .initializer(None)
        .build();

    let decl = Declaration::Declaration {
        specifiers: specs,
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
        specifiers: SpecifierList::builder()
            .specifiers(
                VectorSync::new_sync()
                    .push_back(Specifier::StorageClass(StorageClassSpecifier::Typedef))
                    .push_back(Specifier::Type(TypeSpecifier::Struct(
                        StructOrUnionSpecifier::builder()
                            .name(None)
                            .declarations(Some(vector_sync![StructDeclaration::Declaration {
                                specifiers: SpecifierList::builder()
                                    .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                                    .build(),
                                declarators: VectorSync::new_sync()
                                    .push_back(StructDeclarator::Declarator {
                                        declarator: Declarator::builder()
                                            .pointer(None)
                                            .direct(DirectDeclarator::Identifier(Some(
                                                Intern::new("x".parse().unwrap(),)
                                            )))
                                            .build(),
                                        bitfield_width: None,
                                    })
                                    .push_back(StructDeclarator::Declarator {
                                        declarator: Declarator::builder()
                                            .pointer(None)
                                            .direct(DirectDeclarator::Identifier(Some(
                                                Intern::new("y".parse().unwrap(),)
                                            )))
                                            .build(),
                                        bitfield_width: None,
                                    }),
                            }]))
                            .build(),
                    ))),
            )
            .build(),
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
        specifiers: SpecifierList::builder()
            .specifiers(
                VectorSync::new_sync()
                    .push_back(Specifier::StorageClass(StorageClassSpecifier::Static))
                    .push_back(Specifier::TypeQualifier(TypeQualifier::Const))
                    .push_back(Specifier::Type(TypeSpecifier::Int)),
            )
            .build(),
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
        .specifiers(
            SpecifierList::builder()
                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                .build(),
        )
        .declarator(
            Declarator::builder()
                .pointer(None)
                .direct(DirectDeclarator::Function {
                    declarator: Intern::new(DirectDeclarator::Identifier(Some(Intern::new(
                        "add".parse().unwrap(),
                    )))),
                    params: ParameterTypeList::builder()
                        .parameters(
                            VectorSync::new_sync()
                                .push_back(
                                    ParameterDeclaration::builder()
                                        .specifiers(
                                            SpecifierList::builder()
                                                .specifiers(vector_sync![Specifier::Type(
                                                    TypeSpecifier::Int
                                                )])
                                                .build(),
                                        )
                                        .declarator(Some(ParameterDeclarator::Declarator(
                                            Declarator::builder()
                                                .pointer(None)
                                                .direct(DirectDeclarator::Identifier(Some(
                                                    Intern::new("a".parse().unwrap()),
                                                )))
                                                .build(),
                                        )))
                                        .build(),
                                )
                                .push_back(
                                    ParameterDeclaration::builder()
                                        .specifiers(
                                            SpecifierList::builder()
                                                .specifiers(vector_sync![Specifier::Type(
                                                    TypeSpecifier::Int
                                                )])
                                                .build(),
                                        )
                                        .declarator(Some(ParameterDeclarator::Declarator(
                                            Declarator::builder()
                                                .pointer(None)
                                                .direct(DirectDeclarator::Identifier(Some(
                                                    Intern::new("b".parse().unwrap()),
                                                )))
                                                .build(),
                                        )))
                                        .build(),
                                ),
                        )
                        .variadic(false)
                        .build(),
                })
                .build(),
        )
        .declarations(VectorSync::new_sync())
        .body(
            CompoundStatement::builder()
                .declarations(VectorSync::new_sync())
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
        .declarations(
            VectorSync::new_sync()
                .push_back(ExternalDeclaration::Declaration(typedef_decl))
                .push_back(ExternalDeclaration::Declaration(const_decl))
                .push_back(ExternalDeclaration::Function(func_def)),
        )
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
