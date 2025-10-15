use core::fmt::{self, Write};

use eecee::indent_printer::{IndentContext, IndentDisplay, IndentedFormatter};

#[test]
fn test_indentation_zero_level() {
    let printer = IndentContext::new("  ");
    assert_eq!(format!("{}", printer.indentation()), "");
}

#[test]
fn test_indentation_one_level() {
    let base = IndentContext::new("  ");
    let printer = base.indent(1);
    assert_eq!(format!("{}", printer.indentation()), "  ");
}

#[test]
fn test_indentation_multiple_levels() {
    let base = IndentContext::new("  ");
    let printer = base.indent(3);
    assert_eq!(format!("{}", printer.indentation()), "      ");
}

#[test]
fn test_indent_increment() {
    let printer = IndentContext::new("    ");
    let indented = printer.indent(2);
    assert_eq!(format!("{}", indented.indentation()), "        ");
}

#[test]
fn test_dedent_decrement() {
    let base = IndentContext::new("  ");
    let printer = base.indent(3);
    let dedented = printer.dedent(1);
    assert_eq!(format!("{}", dedented.indentation()), "    ");
}

#[test]
fn test_dedent_saturating() {
    let base = IndentContext::new("  ");
    let printer = base.indent(1);
    let dedented = printer.dedent(5);
    assert_eq!(format!("{}", dedented.indentation()), "");
}

#[test]
fn test_display_method() {
    struct SimpleNode;
    impl IndentDisplay for SimpleNode {
        fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
            writeln!(f.indented()?, "Node")
        }
    }

    let base = IndentContext::new("  ");
    let printer = base.indent(1);
    assert_eq!(format!("{}", printer.display(&SimpleNode)), "  Node\n");
}

#[test]
fn test_with_indent_extension() {
    struct TestNode(String);
    impl IndentDisplay for TestNode {
        fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
            write!(f.indented()?, "{}", self.0)
        }
    }

    let base = IndentContext::new("  ");
    let printer = base.indent(1);
    let node = TestNode("Hello\nWorld".to_string());
    assert_eq!(format!("{}", printer.display(&node)), "  Hello\nWorld");
}
