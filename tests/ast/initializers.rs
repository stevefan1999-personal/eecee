use eecee::ast::*;
use internment::Intern;
use rpds::{VectorSync, vector_sync};

#[test]
fn test_initializer_expression() {
    let expr = Intern::new(Expression::Any(Intern::new("42".to_string())));
    let init = Initializer::Expression(expr);
    assert_eq!(format!("{}", init), "42");
}

#[test]
fn test_initializer_list_empty() {
    let init = Initializer::List {
        items: VectorSync::new_sync(),
        trailing_comma: false,
    };
    assert_eq!(format!("{}", init), "{  }");
}

#[test]
fn test_designator_index() {
    let expr = Intern::new(Expression::Any(Intern::new("5".to_string())));
    let des = Designator::Index(expr);
    assert_eq!(format!("{}", des), "[5]");
}

#[test]
fn test_designator_field() {
    let des = Designator::Field(Intern::new("member".to_string()));
    assert_eq!(format!("{}", des), ".member");
}

#[test]
fn test_designation_display() {
    let designators = VectorSync::new_sync()
        .push_back(Designator::Field(Intern::new("x".to_string())))
        .push_back(Designator::Index(Intern::new(Expression::Any(
            Intern::new("0".to_string()),
        ))));
    let designation = Designation::builder().designators(designators).build();
    assert_eq!(format!("{}", designation), ".x[0] = ");
}

#[test]
fn test_designated_initializer_list() {
    // struct point p = { .x = 10, .y = 20 };
    let init = Initializer::List {
        items: VectorSync::new_sync()
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "x".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::Constant(Constant::Integer(Intern::new("10".to_string()))),
                    ))))
                    .build(),
            )
            .push_back(
                DesignatedInitializer::builder()
                    .designation(Some(
                        Designation::builder()
                            .designators(vector_sync![Designator::Field(Intern::new(
                                "y".to_string()
                            ))])
                            .build(),
                    ))
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::Constant(Constant::Integer(Intern::new("20".to_string()))),
                    ))))
                    .build(),
            ),
        trailing_comma: false,
    };

    let output = format!("{}", init);
    assert_eq!(output, "{ .x = 10, .y = 20 }");
}

#[test]
fn test_initializer_list_empty_with_trailing_comma() {
    // Test Initializer::List with empty items and trailing_comma
    use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};

    let init = Initializer::List {
        items: VectorSync::new_sync(),
        trailing_comma: true,
    };

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&init, &mut f).unwrap();
    // Empty list with trailing comma should still print correctly
    assert_eq!(buffer, "{\n    \n}");
}

#[test]
fn test_initializer_list_with_trailing_comma() {
    // Test Initializer::List with non-empty items and trailing_comma (line 923)
    let init = Initializer::List {
        items: VectorSync::new_sync()
            .push_back(
                DesignatedInitializer::builder()
                    .designation(None)
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::Constant(Constant::Integer(Intern::new("1".to_string()))),
                    ))))
                    .build(),
            )
            .push_back(
                DesignatedInitializer::builder()
                    .designation(None)
                    .initializer(Intern::new(Initializer::Expression(Intern::new(
                        Expression::Constant(Constant::Integer(Intern::new("2".to_string()))),
                    ))))
                    .build(),
            ),
        trailing_comma: true,
    };

    let output = format!("{}", init);
    assert_eq!(output, "{ 1, 2, }");
}

#[test]
fn test_initializer_indent_display_with_items() {
    // Test Initializer IndentDisplay with items (line 1047)
    use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};

    let init = Initializer::List {
        items: vector_sync![
            DesignatedInitializer::builder()
                .designation(None)
                .initializer(Intern::new(Initializer::Expression(Intern::new(
                    Expression::Constant(Constant::Integer(Intern::new("1".to_string())),)
                ))))
                .build()
        ],
        trailing_comma: false,
    };

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&init, &mut f).unwrap();
    assert_eq!(
        buffer,
        r#"{
    1}"#
    );
}

#[test]
fn test_initializer_expression_indent_display() {
    // Test Initializer::Expression in IndentDisplay impl (line 1047)
    use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};

    let expr = Intern::new(Expression::Constant(Constant::Integer(Intern::new(
        "42".to_string(),
    ))));
    let init = Initializer::Expression(expr);

    let printer = IndentContext::new("    ");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&init, &mut f).unwrap();
    assert_eq!(buffer, "42");
}
