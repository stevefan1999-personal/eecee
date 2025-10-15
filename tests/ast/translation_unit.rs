use eecee::ast::*;
use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};
use indoc::indoc;
use internment::Intern;

#[test]
fn test_translation_unit() {
    let specs = SpecifierList {
        specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
    };

    let direct = DirectDeclarator::Identifier(Intern::new("x".to_string()));
    let declarator = Declarator {
        pointer: None,
        direct,
    };

    let init_decl = InitDeclarator {
        declarator,
        initializer: None,
    };

    let decl = Declaration::Declaration {
        specifiers: specs,
        declarators: vec![init_decl],
    };

    let ext_decl = ExternalDeclaration::Declaration(decl);
    let tu = TranslationUnit {
        declarations: vec![ext_decl],
    };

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
        specifiers: SpecifierList {
            specifiers: vec![
                Specifier::StorageClass(StorageClassSpecifier::Typedef),
                Specifier::Type(TypeSpecifier::Struct(StructOrUnionSpecifier {
                    name: None,
                    declarations: Some(vec![StructDeclaration::Declaration {
                        specifiers: SpecifierList {
                            specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                        },
                        declarators: vec![
                            StructDeclarator::Declarator {
                                declarator: Declarator {
                                    pointer: None,
                                    direct: DirectDeclarator::Identifier(Intern::new(
                                        "x".to_string(),
                                    )),
                                },
                                bitfield_width: None,
                            },
                            StructDeclarator::Declarator {
                                declarator: Declarator {
                                    pointer: None,
                                    direct: DirectDeclarator::Identifier(Intern::new(
                                        "y".to_string(),
                                    )),
                                },
                                bitfield_width: None,
                            },
                        ],
                    }]),
                })),
            ],
        },
        declarators: vec![InitDeclarator {
            declarator: Declarator {
                pointer: None,
                direct: DirectDeclarator::Identifier(Intern::new("Point".to_string())),
            },
            initializer: None,
        }],
    };

    let const_decl = Declaration::Declaration {
        specifiers: SpecifierList {
            specifiers: vec![
                Specifier::StorageClass(StorageClassSpecifier::Static),
                Specifier::TypeQualifier(TypeQualifier::Const),
                Specifier::Type(TypeSpecifier::Int),
            ],
        },
        declarators: vec![InitDeclarator {
            declarator: Declarator {
                pointer: None,
                direct: DirectDeclarator::Identifier(Intern::new("MAX".to_string())),
            },
            initializer: Some(Initializer::Expression(Intern::new(Expression::Constant(
                Constant::Integer(Intern::new("100".to_string())),
            )))),
        }],
    };

    let func_def = FunctionDefinition {
        specifiers: SpecifierList {
            specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
        },
        declarator: Declarator {
            pointer: None,
            direct: DirectDeclarator::Function {
                declarator: Intern::new(DirectDeclarator::Identifier(Intern::new(
                    "add".to_string(),
                ))),
                params: ParameterTypeList {
                    parameters: vec![
                        ParameterDeclaration {
                            specifiers: SpecifierList {
                                specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                            },
                            declarator: Some(ParameterDeclarator::Declarator(Declarator {
                                pointer: None,
                                direct: DirectDeclarator::Identifier(Intern::new("a".to_string())),
                            })),
                        },
                        ParameterDeclaration {
                            specifiers: SpecifierList {
                                specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                            },
                            declarator: Some(ParameterDeclarator::Declarator(Declarator {
                                pointer: None,
                                direct: DirectDeclarator::Identifier(Intern::new("b".to_string())),
                            })),
                        },
                    ],
                    variadic: false,
                },
            },
        },
        declarations: vec![],
        body: CompoundStatement {
            declarations: vec![],
            statements: vec![Statement::Return {
                value: Some(Expression::Binary {
                    left: Intern::new(Expression::Identifier(Intern::new("a".to_string()))),
                    op: BinaryOperator::Add,
                    right: Intern::new(Expression::Identifier(Intern::new("b".to_string()))),
                }),
            }],
        },
    };

    let tu = TranslationUnit {
        declarations: vec![
            ExternalDeclaration::Declaration(typedef_decl),
            ExternalDeclaration::Declaration(const_decl),
            ExternalDeclaration::Function(func_def),
        ],
    };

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
