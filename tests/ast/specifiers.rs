use eecee::ast::*;
use rpds::VectorSync;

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
    let specs = SpecifierList::builder()
        .specifiers(
            VectorSync::new_sync()
                .push_back(Specifier::StorageClass(StorageClassSpecifier::Static))
                .push_back(Specifier::Type(TypeSpecifier::Int))
                .push_back(Specifier::TypeQualifier(TypeQualifier::Const)),
        )
        .build();
    assert_eq!(format!("{}", specs), "static int const");
}

#[test]
fn test_specifier_qualifier_list_display() {
    let sql = SpecifierList::builder()
        .specifiers(
            VectorSync::new_sync()
                .push_back(Specifier::Type(TypeSpecifier::Int))
                .push_back(Specifier::TypeQualifier(TypeQualifier::Const)),
        )
        .build();
    assert_eq!(format!("{}", sql), "int const");
}

#[test]
fn test_valid_identifiers() {
    // Valid identifiers
    assert!(Identifier::is_valid_identifier("a").is_ok());
    assert!(Identifier::is_valid_identifier("abc").is_ok());
    assert!(Identifier::is_valid_identifier("a1").is_ok());
    assert!(Identifier::is_valid_identifier("_").is_ok());
    assert!(Identifier::is_valid_identifier("_abc").is_ok());
    assert!(Identifier::is_valid_identifier("a_b_c").is_ok());
    assert!(Identifier::is_valid_identifier("x123").is_ok());
    assert!(Identifier::is_valid_identifier("A").is_ok());
    assert!(Identifier::is_valid_identifier("ABC").is_ok());
    assert!(Identifier::is_valid_identifier("A1").is_ok());
    assert!(Identifier::is_valid_identifier("A_B_C").is_ok());
}

#[test]
fn test_invalid_identifiers() {
    // Invalid identifiers
    assert!(Identifier::is_valid_identifier("").is_err());
    assert!(Identifier::is_valid_identifier("1abc").is_err());
    assert!(Identifier::is_valid_identifier("123").is_err());
    assert!(Identifier::is_valid_identifier("abc-def").is_err());
    assert!(Identifier::is_valid_identifier("abc def").is_err());
    assert!(Identifier::is_valid_identifier("abc.def").is_err());
    assert!(Identifier::is_valid_identifier("abc+def").is_err());
    assert!(Identifier::is_valid_identifier("abc/def").is_err());
    assert!(Identifier::is_valid_identifier("abc*def").is_err());
    assert!(Identifier::is_valid_identifier("abc=def").is_err());
    assert!(Identifier::is_valid_identifier("abc(def)").is_err());
    assert!(Identifier::is_valid_identifier("abc[def]").is_err());
    assert!(Identifier::is_valid_identifier("abc{def}").is_err());
    assert!(Identifier::is_valid_identifier("abc|def").is_err());
    assert!(Identifier::is_valid_identifier("abc&def").is_err());
    assert!(Identifier::is_valid_identifier("abc^def").is_err());
    assert!(Identifier::is_valid_identifier("abc%def").is_err());
    assert!(Identifier::is_valid_identifier("abc#def").is_err());
    assert!(Identifier::is_valid_identifier("abc@def").is_err());
    assert!(Identifier::is_valid_identifier("abc!def").is_err());
    assert!(Identifier::is_valid_identifier("abc~def").is_err());
    assert!(Identifier::is_valid_identifier("abc`def").is_err());
    assert!(Identifier::is_valid_identifier("abc\"def").is_err());
    assert!(Identifier::is_valid_identifier("abc'def").is_err());
    assert!(Identifier::is_valid_identifier("abc;def").is_err());
    assert!(Identifier::is_valid_identifier("abc:def").is_err());
    assert!(Identifier::is_valid_identifier("abc<def").is_err());
    assert!(Identifier::is_valid_identifier("abc>def").is_err());
    assert!(Identifier::is_valid_identifier("abc?def").is_err());
    assert!(Identifier::is_valid_identifier("abc,def").is_err());
    assert!(Identifier::is_valid_identifier("abc.def").is_err());
}

#[test]
fn test_identifier_try_from() {
    // Valid
    assert!(Identifier::try_from("valid").is_ok());
    assert!(Identifier::try_from("_underscore").is_ok());
    assert!(Identifier::try_from("a123").is_ok());
    assert!(Identifier::try_from("a123$1234").is_ok());
    assert!(Identifier::try_from("__").is_ok());
    assert!(Identifier::try_from("_$").is_ok());

    // Invalid
    assert!(Identifier::try_from("").is_err());
    assert!(Identifier::try_from("123invalid").is_err());
    assert!(Identifier::try_from("invalid-name").is_err());
}
