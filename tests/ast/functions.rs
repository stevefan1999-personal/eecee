use eecee::ast::*;
use eecee::indent_printer::IndentContext;
use internment::Intern;
use rpds::{VectorSync, vector_sync};

#[test]
fn test_function_definition_display_no_params_no_body() {
    let func = FunctionDefinition::builder()
        .specifiers(
            SpecifierList::builder()
                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Void)])
                .build(),
        )
        .declarator(
            Declarator::builder()
                .pointer(None)
                .direct(DirectDeclarator::Function {
                    declarator: Intern::new(DirectDeclarator::Identifier(Some(Intern::new(
                        "foo".parse().unwrap(),
                    )))),
                    params: ParameterTypeList::builder()
                        .parameters(VectorSync::new_sync())
                        .variadic(false)
                        .build(),
                })
                .build(),
        )
        .declarations(VectorSync::new_sync())
        .body(
            CompoundStatement::builder()
                .declarations(VectorSync::new_sync())
                .statements(VectorSync::new_sync())
                .build(),
        )
        .build();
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
    let func = FunctionDefinition::builder()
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
                .statements(VectorSync::new_sync())
                .build(),
        )
        .build();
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
    let func = FunctionDefinition::builder()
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
                        "main".parse().unwrap(),
                    )))),
                    params: ParameterTypeList::builder()
                        .parameters(VectorSync::new_sync())
                        .variadic(false)
                        .build(),
                })
                .build(),
        )
        .declarations(VectorSync::new_sync())
        .body(
            CompoundStatement::builder()
                .declarations(VectorSync::new_sync())
                .statements(vector_sync![return_stmt])
                .build(),
        )
        .build();
    let expected = "int main()\n{\n    return 0;\n}\n";
    let printer = IndentContext::new("    ");
    let output = format!("{}", printer.display(&func));
    assert_eq!(output, expected);
}

#[test]
fn test_function_definition_display_complex() {
    let func = FunctionDefinition::builder()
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
                        "complex_func".parse().unwrap(),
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
                                                    TypeSpecifier::Char
                                                )])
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
                                        "result".parse().unwrap()
                                    ))))
                                    .build()
                            )
                            .initializer(Some(Initializer::Expression(Intern::new(
                                Expression::Any(Intern::new("0".to_string()),)
                            ))))
                            .build()
                    ],
                }])
                .statements(vector_sync![Statement::Return {
                    value: Some(Expression::Any(Intern::new("result".to_string()))),
                }])
                .build(),
        )
        .build();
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
    let func = FunctionDefinition::builder()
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
                        "main".parse().unwrap(),
                    )))),
                    params: ParameterTypeList::builder()
                        .parameters(VectorSync::new_sync())
                        .variadic(false)
                        .build(),
                })
                .build(),
        )
        .declarations(VectorSync::new_sync())
        .body(
            CompoundStatement::builder()
                .declarations(VectorSync::new_sync())
                .statements(vector_sync![body_stmt])
                .build(),
        )
        .build();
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
