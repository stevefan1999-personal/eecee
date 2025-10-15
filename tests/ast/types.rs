use eecee::ast::*;
use rpds::{VectorSync, vector_sync};

#[test]
fn test_typename_with_abstract_declarator() {
    // Test TypeName with declarator
    let typename = TypeName::builder()
        .specifiers(
            SpecifierList::builder()
                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Int)])
                .build(),
        )
        .declarator(Some(
            AbstractDeclarator::builder()
                .pointer(Some(
                    Pointer::builder()
                        .qualifiers(vector_sync![TypeQualifier::Const])
                        .next(None)
                        .build(),
                ))
                .direct(None)
                .build(),
        ))
        .build();
    assert_eq!(format!("{}", typename), "int * const");
}

#[test]
fn test_typename_without_declarator() {
    let typename = TypeName::builder()
        .specifiers(
            SpecifierList::builder()
                .specifiers(vector_sync![Specifier::Type(TypeSpecifier::Double)])
                .build(),
        )
        .declarator(None)
        .build();
    assert_eq!(format!("{}", typename), "double");
}

#[test]
fn test_typename_with_multiple_specifiers() {
    let typename = TypeName::builder()
        .specifiers(
            SpecifierList::builder()
                .specifiers(
                    VectorSync::new_sync()
                        .push_back(Specifier::Type(TypeSpecifier::Unsigned))
                        .push_back(Specifier::Type(TypeSpecifier::Long))
                        .push_back(Specifier::Type(TypeSpecifier::Long)),
                )
                .build(),
        )
        .declarator(None)
        .build();
    assert_eq!(format!("{}", typename), "unsigned long long");
}
