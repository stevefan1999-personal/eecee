use eecee::ast::*;

#[test]
fn test_typename_with_abstract_declarator() {
    // Test TypeName with declarator
    let typename = TypeName {
        specifiers: SpecifierList {
            specifiers: vec![Specifier::Type(TypeSpecifier::Int)],
        },
        declarator: Some(AbstractDeclarator {
            pointer: Some(Pointer {
                qualifiers: vec![TypeQualifier::Const],
                next: None,
            }),
            direct: None,
        }),
    };
    assert_eq!(format!("{}", typename), "int * const");
}

#[test]
fn test_typename_without_declarator() {
    let typename = TypeName {
        specifiers: SpecifierList {
            specifiers: vec![Specifier::Type(TypeSpecifier::Double)],
        },
        declarator: None,
    };
    assert_eq!(format!("{}", typename), "double");
}

#[test]
fn test_typename_with_multiple_specifiers() {
    let typename = TypeName {
        specifiers: SpecifierList {
            specifiers: vec![
                Specifier::Type(TypeSpecifier::Unsigned),
                Specifier::Type(TypeSpecifier::Long),
                Specifier::Type(TypeSpecifier::Long),
            ],
        },
        declarator: None,
    };
    assert_eq!(format!("{}", typename), "unsigned long long");
}
