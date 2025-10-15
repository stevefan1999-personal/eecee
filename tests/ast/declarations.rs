use eecee::ast::*;
use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};
use internment::Intern;

#[test]
fn test_static_assert_declaration() {
    let sa = StaticAssertDeclaration {
        condition: Intern::new(Expression::Any(Intern::new("sizeof(int) == 4".to_string()))),
        message: Intern::new("\"int must be 4 bytes\"".to_string()),
    };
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
    let specs = SpecifierList {
        specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
    };
    let direct = DirectDeclarator::Identifier(Intern::new("x".to_string()));
    let declarator = Declarator {
        pointer: None,
        direct,
    };
    let init = Intern::new(Expression::Any(Intern::new("10".to_string())));
    let init_decl = InitDeclarator {
        declarator,
        initializer: Some(Initializer::Expression(init)),
    };
    let decl = Declaration::Declaration {
        specifiers: specs,
        declarators: vec![init_decl],
    };

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&decl, &mut f).unwrap();
    assert_eq!(buffer, "int x = 10;\n");
}

#[test]
fn test_function_definition_simple() {
    let specs = SpecifierList {
        specifiers: vec![Specifier::Type(TypeSpecifier::Void)],
    };

    let direct = DirectDeclarator::Identifier(Intern::new("test".to_string()));
    let declarator = Declarator {
        pointer: None,
        direct,
    };

    let body = CompoundStatement {
        declarations: vec![],
        statements: vec![],
    };

    let func_def = FunctionDefinition {
        specifiers: specs,
        declarator,
        declarations: vec![],
        body,
    };

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&func_def, &mut f).unwrap();
    assert_eq!(buffer, "void test()\n{\n}\n");
}

#[test]
fn test_external_declaration_function() {
    let specs = SpecifierList {
        specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
    };

    let direct = DirectDeclarator::Identifier(Intern::new("main".to_string()));
    let declarator = Declarator {
        pointer: None,
        direct,
    };

    let body = CompoundStatement {
        declarations: vec![],
        statements: vec![Statement::Return {
            value: Some(Expression::Any(Intern::new("0".to_string()))),
        }],
    };

    let func_def = FunctionDefinition {
        specifiers: specs,
        declarator,
        declarations: vec![],
        body,
    };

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
    let sa = StaticAssertDeclaration {
        condition: Intern::new(Expression::Binary {
            left: Intern::new(Expression::SizeofType(Intern::new(TypeName {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                },
                declarator: None,
            }))),
            op: BinaryOperator::Eq,
            right: Intern::new(Expression::Constant(Constant::Integer(Intern::new(
                "4".to_string(),
            )))),
        }),
        message: Intern::new(r#""int must be 4 bytes""#.to_string()),
    };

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
    let specs = SpecifierList {
        specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
    };

    let ptr = Pointer {
        qualifiers: vec![],
        next: None,
    };

    let params = ParameterTypeList {
        parameters: vec![
            ParameterDeclaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Void)],
                },
                declarator: Some(ParameterDeclarator::Declarator(Declarator {
                    pointer: Some(Pointer {
                        qualifiers: vec![],
                        next: None,
                    }),
                    direct: DirectDeclarator::Identifier(Intern::new("data".to_string())),
                })),
            },
            ParameterDeclaration {
                specifiers: SpecifierList {
                    specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
                },
                declarator: Some(ParameterDeclarator::Declarator(Declarator {
                    pointer: None,
                    direct: DirectDeclarator::Identifier(Intern::new("code".to_string())),
                })),
            },
        ],
        variadic: false,
    };

    let declarator = Declarator {
        pointer: Some(ptr),
        direct: DirectDeclarator::Function {
            declarator: Intern::new(DirectDeclarator::Declarator(Intern::new(Declarator {
                pointer: None,
                direct: DirectDeclarator::Identifier(Intern::new("callback".to_string())),
            }))),
            params,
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
    assert_eq!(buffer, "int (*callback)(void *data, int code);\n");
}

#[test]
fn test_function_definition_with_old_style_declarations() {
    // Test FunctionDefinition with non-empty declarations
    let specs = SpecifierList {
        specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
    };

    let declarator = Declarator {
        pointer: None,
        direct: DirectDeclarator::Function {
            declarator: Intern::new(DirectDeclarator::Identifier(Intern::new(
                "oldstyle".to_string(),
            ))),
            params: ParameterTypeList {
                parameters: vec![],
                variadic: false,
            },
        },
    };

    // Old-style function with parameter declarations
    let param_decl = Declaration::Declaration {
        specifiers: SpecifierList {
            specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
        },
        declarators: vec![InitDeclarator {
            declarator: Declarator {
                pointer: None,
                direct: DirectDeclarator::Identifier(Intern::new("x".to_string())),
            },
            initializer: None,
        }],
    };

    let func_def = FunctionDefinition {
        specifiers: specs,
        declarator,
        declarations: vec![param_decl],
        body: CompoundStatement {
            declarations: vec![],
            statements: vec![],
        },
    };

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&func_def, &mut f).unwrap();
    assert_eq!(buffer, "int oldstyle()\nint x;\n\n{\n}\n");
}
