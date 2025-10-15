use eecee::ast::*;
use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};
use internment::Intern;
use rpds::{VectorSync, vector_sync};

#[test]
fn test_static_assert_declaration() {
    let sa = StaticAssertDeclaration::builder()
        .condition(Intern::new(Expression::Any(Intern::new(
            "sizeof(int) == 4".to_string(),
        ))))
        .message(Intern::new("\"int must be 4 bytes\"".to_string()))
        .build();
    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    let decl = Declaration::StaticAssert(sa);
    IndentDisplay::fmt(&decl, &mut f).unwrap();
    assert_eq!(
        buffer,
        "_Static_assert(sizeof(int) == 4, \"int must be 4 bytes\");\n"
    );
}

#[test]
fn test_declaration_empty() {
    let decl = Declaration::Empty;
    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&decl, &mut f).unwrap();
    assert_eq!(buffer, ";\n");
}

#[test]
fn test_declaration_with_init_declarator() {
    let specs = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();
    let direct = DirectDeclarator::Identifier(Some(Intern::new("x".parse().unwrap())));
    let declarator = Declarator::builder().pointer(None).direct(direct).build();
    let init = Intern::new(Expression::Any(Intern::new("10".to_string())));
    let init_decl = InitDeclarator::builder()
        .declarator(declarator)
        .initializer(Some(Initializer::Expression(init)))
        .build();
    let decl = Declaration::Declaration {
        specifiers: specs,
        declarators: vector_sync![init_decl],
    };

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&decl, &mut f).unwrap();
    assert_eq!(buffer, "int x = 10;\n");
}

#[test]
fn test_function_definition_simple() {
    let specs = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Void)])
        .build();

    let direct = DirectDeclarator::Identifier(Some(Intern::new("test".parse().unwrap())));
    let declarator = Declarator::builder().pointer(None).direct(direct).build();

    let body = CompoundStatement::builder()
        .declarations(VectorSync::new_sync())
        .statements(VectorSync::new_sync())
        .build();

    let func_def = FunctionDefinition::builder()
        .specifiers(specs)
        .declarator(declarator)
        .declarations(VectorSync::new_sync())
        .body(body)
        .build();

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&func_def, &mut f).unwrap();
    assert_eq!(buffer, "void test()\n{\n}\n");
}

#[test]
fn test_external_declaration_function() {
    let specs = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();

    let direct = DirectDeclarator::Identifier(Some(Intern::new("main".parse().unwrap())));
    let declarator = Declarator::builder().pointer(None).direct(direct).build();

    let body = CompoundStatement::builder()
        .declarations(VectorSync::new_sync())
        .statements(vector_sync![Statement::Return {
            value: Some(Expression::Any(Intern::new("0".to_string()))),
        }])
        .build();

    let func_def = FunctionDefinition::builder()
        .specifiers(specs)
        .declarator(declarator)
        .declarations(VectorSync::new_sync())
        .body(body)
        .build();

    let ext_decl = ExternalDeclaration::Function(func_def);
    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&ext_decl, &mut f).unwrap();
    assert_eq!(buffer, "int main()\n{\n    return 0;\n}\n");
}

#[test]
fn test_static_assert() {
    // _Static_assert(sizeof(int) == 4, "int must be 4 bytes");
    let sa = StaticAssertDeclaration::builder()
        .condition(Intern::new(Expression::Binary {
            left: Intern::new(Expression::SizeofType(Intern::new(
                TypeName::builder()
                    .specifiers(
                        SpecifierList::builder()
                            .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                            .build(),
                    )
                    .declarator(None)
                    .build(),
            ))),
            op: BinaryOperator::Eq,
            right: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
                "4".to_string(),
            )))),
        }))
        .message(Intern::new(r#""int must be 4 bytes""#.to_string()))
        .build();

    let decl = Declaration::StaticAssert(sa);
    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&decl, &mut f).unwrap();

    assert_eq!(
        buffer,
        r#"_Static_assert(sizeof(int) == 4, "int must be 4 bytes");
"#
    );
}

#[test]
fn test_function_pointer_declaration() {
    // int (*callback)(void *data, int code);
    let specs = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();

    let ptr = Pointer::builder()
        .qualifiers(VectorSync::new_sync())
        .next(None)
        .build();

    let params = ParameterTypeList::builder()
        .parameters(
            VectorSync::new_sync()
                .push_back(
                    ParameterDeclaration::builder()
                        .specifiers(
                            SpecifierList::builder()
                                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Void)])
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
                                    "data".parse().unwrap(),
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
                                    "code".parse().unwrap(),
                                ))))
                                .build(),
                        )))
                        .build(),
                ),
        )
        .variadic(false)
        .build();

    let declarator = Declarator::builder()
        .pointer(Some(ptr))
        .direct(DirectDeclarator::Function {
            declarator: Intern::new(DirectDeclarator::Declarator(Intern::new(
                Declarator::builder()
                    .pointer(None)
                    .direct(DirectDeclarator::Identifier(Some(Intern::new(
                        "callback".parse().unwrap(),
                    ))))
                    .build(),
            ))),
            params,
        })
        .build();

    let decl = Declaration::Declaration {
        specifiers: specs,
        declarators: vector_sync![
            InitDeclarator::builder()
                .declarator(declarator)
                .initializer(None)
                .build()
        ],
    };

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&decl, &mut f).unwrap();
    assert_eq!(buffer, "int (*callback)(void *data, int code);\n");
}

#[test]
fn test_function_definition_with_old_style_declarations() {
    // Test FunctionDefinition with non-empty declarations
    let specs = SpecifierList::builder()
        .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
        .build();

    let declarator = Declarator::builder()
        .pointer(None)
        .direct(DirectDeclarator::Function {
            declarator: Intern::new(DirectDeclarator::Identifier(Some(Intern::new(
                "oldstyle".parse().unwrap(),
            )))),
            params: ParameterTypeList::builder()
                .parameters(VectorSync::new_sync())
                .variadic(false)
                .build(),
        })
        .build();

    // Old-style function with parameter declarations
    let param_decl = Declaration::Declaration {
        specifiers: SpecifierList::builder()
            .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
            .build(),
        declarators: vector_sync![
            InitDeclarator::builder()
                .declarator(
                    Declarator::builder()
                        .pointer(None)
                        .direct(DirectDeclarator::Identifier(Some(Intern::new(
                            "x".parse().unwrap()
                        ))))
                        .build()
                )
                .initializer(None)
                .build()
        ],
    };

    let func_def = FunctionDefinition::builder()
        .specifiers(specs)
        .declarator(declarator)
        .declarations(vector_sync![param_decl])
        .body(
            CompoundStatement::builder()
                .declarations(VectorSync::new_sync())
                .statements(VectorSync::new_sync())
                .build(),
        )
        .build();

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&func_def, &mut f).unwrap();
    assert_eq!(buffer, "int oldstyle()\nint x;\n\n{\n}\n");
}
