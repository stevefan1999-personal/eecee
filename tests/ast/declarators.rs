use eecee::ast::*;
use internment::Intern;
use rpds::vector_sync;

#[test]
fn test_pointer_display() {
    let ptr = Pointer {
        qualifiers: vector_sync![],
        next: None,
    };
    assert_eq!(format!("{}", ptr), "*");

    let const_ptr = Pointer {
        qualifiers: vector_sync![TypeQualifier::Const],
        next: None,
    };
    assert_eq!(format!("{}", const_ptr), "* const");
}

#[test]
fn test_pointer_chain_display() {
    let inner_ptr = Pointer {
        qualifiers: vector_sync![],
        next: None,
    };
    let outer_ptr = Pointer {
        qualifiers: vector_sync![TypeQualifier::Const],
        next: Some(Intern::new(inner_ptr)),
    };
    assert_eq!(format!("{}", outer_ptr), "* const*");
}

#[test]
fn test_direct_declarator_identifier() {
    let decl = DirectDeclarator::Identifier(Some(Intern::new("foo".parse().unwrap())));
    assert_eq!(format!("{}", decl), "foo");
}

#[test]
fn test_direct_declarator_array() {
    let id = DirectDeclarator::Identifier(Some(Intern::new("arr".parse().unwrap())));
    let arr = DirectDeclarator::Array {
        declarator: Intern::new(id),
        qualifiers: vector_sync![],
        size: ArraySize::Expression(Intern::new(Expression::Any(Intern::new("10".to_string())))),
    };
    assert_eq!(format!("{}", arr), "arr[10]");
}

#[test]
fn test_array_size_display() {
    assert_eq!(format!("{}", ArraySize::Unknown), "");
    assert_eq!(format!("{}", ArraySize::VariableLength), "*");

    let expr = Intern::new(Expression::Any(Intern::new("5".to_string())));
    assert_eq!(format!("{}", ArraySize::Expression(expr)), "5");

    let static_expr = Intern::new(Expression::Any(Intern::new("10".to_string())));
    assert_eq!(format!("{}", ArraySize::Static(static_expr)), "static 10");
}

#[test]
fn test_declarator_display() {
    let direct = DirectDeclarator::Identifier(Some(Intern::new("x".parse().unwrap())));
    let decl = Declarator {
        pointer: None,
        direct,
    };
    assert_eq!(format!("{}", decl), "x");
}

#[test]
fn test_declarator_with_pointer() {
    let direct = DirectDeclarator::Identifier(Some(Intern::new("ptr".parse().unwrap())));
    let ptr = Pointer {
        qualifiers: vector_sync![],
        next: None,
    };
    let decl = Declarator {
        pointer: Some(ptr),
        direct,
    };
    assert_eq!(format!("{}", decl), "*ptr");
}

#[test]
fn test_parameter_type_list_display() {
    let param = ParameterDeclaration {
        specifiers: SpecifierList {
            specifiers: vector_sync![Specifier::Type(TypeSpecifier::Int)],
        },
        declarator: None,
    };
    let params = ParameterTypeList {
        parameters: vector_sync![param],
        variadic: false,
    };
    assert_eq!(format!("{}", params), "int");
}

#[test]
fn test_parameter_type_list_variadic() {
    let param = ParameterDeclaration {
        specifiers: SpecifierList {
            specifiers: vector_sync![Specifier::Type(TypeSpecifier::Int)],
        },
        declarator: None,
    };
    let params = ParameterTypeList {
        parameters: vector_sync![param],
        variadic: true,
    };
    assert_eq!(format!("{}", params), "int, ...");
}

#[test]
fn test_abstract_declarator_display() {
    let ptr = Pointer {
        qualifiers: vector_sync![],
        next: None,
    };
    let abs_decl = AbstractDeclarator {
        pointer: Some(ptr),
        direct: None,
    };
    assert_eq!(format!("{}", abs_decl), "*");
}

#[test]
fn test_direct_abstract_declarator_array() {
    let size = ArraySize::Expression(Intern::new(Expression::Any(Intern::new("10".to_string()))));
    let dad = DirectAbstractDeclarator::Array {
        declarator: None,
        qualifiers: vector_sync![],
        size,
    };
    assert_eq!(format!("{}", dad), "[10]");
}

#[test]
fn test_direct_abstract_declarator_function() {
    let dad = DirectAbstractDeclarator::Function {
        declarator: None,
        params: None,
    };
    assert_eq!(format!("{}", dad), "()");
}

#[test]
fn test_old_style_function_declarator() {
    // Test DirectDeclarator::OldStyleFunction
    let old_style = DirectDeclarator::OldStyleFunction {
        declarator: Intern::new(DirectDeclarator::Identifier(Some(Intern::new(
            "func".parse().unwrap(),
        )))),
        identifiers: vector_sync![
            Intern::new("a".parse().unwrap()),
            Intern::new("b".parse().unwrap()),
            Intern::new("c".parse().unwrap())
        ],
    };
    assert_eq!(format!("{}", old_style), "func(a, b, c)");
}

#[test]
fn test_array_size_static_qualified() {
    // Test ArraySize::StaticQualified
    let size = ArraySize::StaticQualified {
        qualifiers: vector_sync![TypeQualifier::Const, TypeQualifier::Restrict],
        size: Intern::new(Expression::Any(Intern::new("10".to_string()))),
    };
    assert_eq!(format!("{}", size), "static const restrict 10");
}

#[test]
fn test_parameter_declarator_abstract() {
    // Test ParameterDeclarator::Abstract
    let param = ParameterDeclaration {
        specifiers: SpecifierList {
            specifiers: vector_sync![Specifier::Type(TypeSpecifier::Int)],
        },
        declarator: Some(ParameterDeclarator::Abstract(AbstractDeclarator {
            pointer: Some(Pointer {
                qualifiers: vector_sync![],
                next: None,
            }),
            direct: None,
        })),
    };
    assert_eq!(format!("{}", param), "int *");
}

#[test]
fn test_direct_abstract_declarator_declarator() {
    // Test DirectAbstractDeclarator::Declarator
    let inner = AbstractDeclarator {
        pointer: Some(Pointer {
            qualifiers: vector_sync![],
            next: None,
        }),
        direct: None,
    };
    let dad = DirectAbstractDeclarator::Declarator(Intern::new(inner));
    assert_eq!(format!("{}", dad), "(*)");
}

#[test]
fn test_direct_abstract_declarator_function_with_declarator() {
    // Test DirectAbstractDeclarator::Function with declarator
    let inner_dad = DirectAbstractDeclarator::Array {
        declarator: None,
        qualifiers: vector_sync![],
        size: ArraySize::Unknown,
    };
    let func_dad = DirectAbstractDeclarator::Function {
        declarator: Some(Intern::new(inner_dad)),
        params: None,
    };
    assert_eq!(format!("{}", func_dad), "[]()");
}

#[test]
fn test_direct_abstract_declarator_function_with_params() {
    // Test DirectAbstractDeclarator::Function with params
    let params = ParameterTypeList {
        parameters: vector_sync![ParameterDeclaration {
            specifiers: SpecifierList {
                specifiers: vector_sync![Specifier::Type(TypeSpecifier::Int)],
            },
            declarator: None,
        }],
        variadic: false,
    };
    let func_dad = DirectAbstractDeclarator::Function {
        declarator: None,
        params: Some(params),
    };
    assert_eq!(format!("{}", func_dad), "(int)");
}

#[test]
fn test_declarator_array_with_pointer() {
    // Test Declarator display with pointer and array
    let declarator = Declarator {
        pointer: Some(Pointer {
            qualifiers: vector_sync![],
            next: None,
        }),
        direct: DirectDeclarator::Array {
            declarator: Intern::new(DirectDeclarator::Identifier(Some(Intern::new(
                "arr".parse().unwrap(),
            )))),
            qualifiers: vector_sync![],
            size: ArraySize::Expression(Intern::new(Expression::Any(Intern::new(
                "10".to_string(),
            )))),
        },
    };
    assert_eq!(format!("{}", declarator), "(*arr)[10]");
}

#[test]
fn test_declarator_function_with_pointer_and_inner_declarator() {
    // Test Declarator with pointer and function where inner is Declarator
    let inner_declarator = Declarator {
        pointer: None,
        direct: DirectDeclarator::Identifier(Some(Intern::new("fp".parse().unwrap()))),
    };

    let declarator = Declarator {
        pointer: Some(Pointer {
            qualifiers: vector_sync![],
            next: None,
        }),
        direct: DirectDeclarator::Function {
            declarator: Intern::new(DirectDeclarator::Declarator(Intern::new(inner_declarator))),
            params: ParameterTypeList {
                parameters: vector_sync![],
                variadic: false,
            },
        },
    };
    assert_eq!(format!("{}", declarator), "(*fp)()");
}

#[test]
fn test_declarator_pointer_with_identifier() {
    // Test Declarator with pointer and Identifier (covers default case, line 1094)
    let declarator = Declarator {
        pointer: Some(Pointer {
            qualifiers: vector_sync![],
            next: None,
        }),
        direct: DirectDeclarator::Identifier(Some(Intern::new("x".parse().unwrap()))),
    };
    assert_eq!(format!("{}", declarator), "*x");
}

#[test]
fn test_declarator_pointer_with_nested_declarator() {
    // Test Declarator with pointer and nested Declarator (covers default case, line 1094)
    let declarator = Declarator {
        pointer: Some(Pointer {
            qualifiers: vector_sync![TypeQualifier::Const],
            next: None,
        }),
        direct: DirectDeclarator::Declarator(Intern::new(Declarator {
            pointer: None,
            direct: DirectDeclarator::Identifier(Some(Intern::new("y".parse().unwrap()))),
        })),
    };
    assert_eq!(format!("{}", declarator), "* const(y)");
}

#[test]
fn test_declarator_function_pointer_with_identifier() {
    // Test line 1083: pointer + Function where inner declarator is Identifier (not Declarator)
    let declarator = Declarator {
        pointer: Some(Pointer {
            qualifiers: vector_sync![],
            next: None,
        }),
        direct: DirectDeclarator::Function {
            declarator: Intern::new(DirectDeclarator::Identifier(Some(Intern::new(
                "func".parse().unwrap(),
            )))),
            params: ParameterTypeList {
                parameters: vector_sync![],
                variadic: false,
            },
        },
    };
    assert_eq!(format!("{}", declarator), "(*func)()");
}

#[test]
fn test_abstract_declarator_only_direct() {
    // Test AbstractDeclarator with only direct, no pointer (line 1194)
    let abs_decl = AbstractDeclarator {
        pointer: None,
        direct: Some(DirectAbstractDeclarator::Array {
            declarator: None,
            qualifiers: vector_sync![],
            size: ArraySize::Expression(Intern::new(Expression::Constant(Constant::Integer(
                Intern::new("5".to_string()),
            )))),
        }),
    };
    assert_eq!(format!("{}", abs_decl), "[5]");
}

#[test]
fn test_direct_abstract_declarator_array_with_declarator() {
    // Test DirectAbstractDeclarator::Array with a declarator (line 1211)
    let inner = DirectAbstractDeclarator::Function {
        declarator: None,
        params: None,
    };
    let array_dad = DirectAbstractDeclarator::Array {
        declarator: Some(Intern::new(inner)),
        qualifiers: vector_sync![],
        size: ArraySize::Expression(Intern::new(Expression::Constant(Constant::Integer(
            Intern::new("10".to_string()),
        )))),
    };
    assert_eq!(format!("{}", array_dad), "()[10]");
}
