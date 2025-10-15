use eecee::ast::*;
use eecee::indent_printer::IndentContext;
use internment::Intern;

#[test]
fn test_function_definition_display_no_params_no_body() {
    let func = FunctionDefinition {
        specifiers: SpecifierList {
            specifiers: vec![Specifier::Type(TypeSpecifier::Void)],
        },
        declarator: Declarator {
            pointer: None,
            direct: DirectDeclarator::Function {
                declarator: Intern::new(DirectDeclarator::Identifier(Intern::new(
                    "foo".to_string(),
                ))),
                params: ParameterTypeList {
                    parameters: vec![],
                    variadic: false,
                },
            },
        },
        declarations: vec![],
        body: CompoundStatement {
            declarations: vec![],
            statements: vec![],
        },
    };
    let expected = r#"void foo()
{
}
"#;
    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&func));
    assert_eq!(output, expected);
}

#[test]
fn test_function_definition_display_with_params() {
    let func = FunctionDefinition {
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
            statements: vec![],
        },
    };
    let expected = r#"int add(int a, int b)
{
}
"#;
    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&func));
    assert_eq!(output, expected);
}

#[test]
fn test_function_definition_display_with_body() {
    let return_stmt = Statement::Return {
        value: Some(Expression::Any(Intern::new("0".to_string()))),
    };
    let func = FunctionDefinition {
        specifiers: SpecifierList {
            specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
        },
        declarator: Declarator {
            pointer: None,
            direct: DirectDeclarator::Function {
                declarator: Intern::new(DirectDeclarator::Identifier(Intern::new(
                    "main".to_string(),
                ))),
                params: ParameterTypeList {
                    parameters: vec![],
                    variadic: false,
                },
            },
        },
        declarations: vec![],
        body: CompoundStatement {
            declarations: vec![],
            statements: vec![return_stmt],
        },
    };
    let expected = "int main()\n{\n    return 0;\n}\n";
    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&func));
    assert_eq!(output, expected);
}

#[test]
fn test_function_definition_display_complex() {
    let func = FunctionDefinition {
        specifiers: SpecifierList {
            specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
        },
        declarator: Declarator {
            pointer: None,
            direct: DirectDeclarator::Function {
                declarator: Intern::new(DirectDeclarator::Identifier(Intern::new(
                    "complex_func".to_string(),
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
                                specifiers: vec![Specifier::Type(TypeSpecifier::Char)],
                            },
                            declarator: Some(ParameterDeclarator::Declarator(Declarator {
                                pointer: Some(Pointer {
                                    qualifiers: vec![],
                                    next: None,
                                }),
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
            declarations: vec![Declaration::Declaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                },
                declarators: vec![InitDeclarator {
                    declarator: Declarator {
                        pointer: None,
                        direct: DirectDeclarator::Identifier(Intern::new("result".to_string())),
                    },
                    initializer: Some(Initializer::Expression(Intern::new(Expression::Any(
                        Intern::new("0".to_string()),
                    )))),
                }],
            }],
            statements: vec![Statement::Return {
                value: Some(Expression::Any(Intern::new("result".to_string()))),
            }],
        },
    };
    let expected = r#"int complex_func(int a, char *b)
{
    int result = 0;
    return result;
}
"#;
    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&func));
    assert_eq!(output, expected);
}

#[test]
fn test_pretty_print_function_definition() {
    let body_stmt = Statement::Return {
        value: Some(Expression::Any(Intern::new("42".to_string()))),
    };
    let func = FunctionDefinition {
        specifiers: SpecifierList {
            specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
        },
        declarator: Declarator {
            pointer: None,
            direct: DirectDeclarator::Function {
                declarator: Intern::new(DirectDeclarator::Identifier(Intern::new(
                    "main".to_string(),
                ))),
                params: ParameterTypeList {
                    parameters: vec![],
                    variadic: false,
                },
            },
        },
        declarations: vec![],
        body: CompoundStatement {
            declarations: vec![],
            statements: vec![body_stmt],
        },
    };
    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&func));
    assert_eq!(
        output,
        r#"int main()
{
    return 42;
}
"#
    );
}
