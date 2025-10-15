use eecee::ast::*;

#[test]
fn test_binary_operator_display() {
    assert_eq!(format!("{}", BinaryOperator::Add), "+");
    assert_eq!(format!("{}", BinaryOperator::Assign), "=");
    assert_eq!(format!("{}", BinaryOperator::Eq), "==");
    assert_eq!(format!("{}", BinaryOperator::ShlAssign), "<<=");
}

#[test]
fn test_unary_operator_display() {
    assert_eq!(format!("{}", UnaryOperator::Pos), "+");
    assert_eq!(format!("{}", UnaryOperator::Dereference), "*");
    assert_eq!(format!("{}", UnaryOperator::Inc { post: true }), "++");
}
