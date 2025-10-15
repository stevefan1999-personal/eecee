use eecee::ast::*;

#[test]
fn test_storage_class_specifier_display() {
    assert_eq!(format!("{}", StorageClassSpecifier::Typedef), "typedef");
    assert_eq!(format!("{}", StorageClassSpecifier::Extern), "extern");
    assert_eq!(format!("{}", StorageClassSpecifier::Static), "static");
    assert_eq!(
        format!("{}", StorageClassSpecifier::ThreadLocal),
        "_Thread_local"
    );
    assert_eq!(format!("{}", StorageClassSpecifier::Auto), "auto");
    assert_eq!(format!("{}", StorageClassSpecifier::Register), "register");
}

#[test]
fn test_type_qualifier_display() {
    assert_eq!(format!("{}", TypeQualifier::Const), "const");
    assert_eq!(format!("{}", TypeQualifier::Restrict), "restrict");
    assert_eq!(format!("{}", TypeQualifier::Volatile), "volatile");
    assert_eq!(format!("{}", TypeQualifier::Atomic), "_Atomic");
}

#[test]
fn test_function_specifier_display() {
    assert_eq!(format!("{}", FunctionSpecifier::Inline), "inline");
    assert_eq!(format!("{}", FunctionSpecifier::Noreturn), "_Noreturn");
}

#[test]
fn test_type_specifier_display() {
    assert_eq!(format!("{}", TypeSpecifier::Void), "void");
    assert_eq!(format!("{}", TypeSpecifier::Char), "char");
    assert_eq!(format!("{}", TypeSpecifier::Short), "short");
    assert_eq!(format!("{}", TypeSpecifier::Int), "int");
    assert_eq!(format!("{}", TypeSpecifier::Long), "long");
    assert_eq!(format!("{}", TypeSpecifier::Float), "float");
    assert_eq!(format!("{}", TypeSpecifier::Double), "double");
    assert_eq!(format!("{}", TypeSpecifier::Signed), "signed");
    assert_eq!(format!("{}", TypeSpecifier::Unsigned), "unsigned");
    assert_eq!(format!("{}", TypeSpecifier::Bool), "_Bool");
    assert_eq!(format!("{}", TypeSpecifier::Complex), "_Complex");
    assert_eq!(format!("{}", TypeSpecifier::Imaginary), "_Imaginary");
}

#[test]
fn test_declaration_specifiers_display() {
    let specs = SpecifierList {
        specifiers: vec![
            Specifier::StorageClass(StorageClassSpecifier::Static),
            Specifier::Type(TypeSpecifier::Int),
            Specifier::TypeQualifier(TypeQualifier::Const),
        ],
    };
    assert_eq!(format!("{}", specs), "static int const");
}

#[test]
fn test_specifier_qualifier_list_display() {
    let sql = SpecifierList {
        specifiers: vec![
            Specifier::Type(TypeSpecifier::Int),
            Specifier::TypeQualifier(TypeQualifier::Const),
        ],
    };
    assert_eq!(format!("{}", sql), "int const");
}
