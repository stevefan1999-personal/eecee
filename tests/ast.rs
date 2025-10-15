// Modular test structure for AST tests
// Tests are organized by AST component type for better organization and maintainability

#[path = "ast/types.rs"]
mod types;

#[path = "ast/functions.rs"]
mod functions;

#[path = "ast/operators.rs"]
mod operators;

#[path = "ast/statements.rs"]
mod statements;

#[path = "ast/expressions.rs"]
mod expressions;

#[path = "ast/declarators.rs"]
mod declarators;

#[path = "ast/specifiers.rs"]
mod specifiers;

#[path = "ast/initializers.rs"]
mod initializers;

#[path = "ast/declarations.rs"]
mod declarations;

#[path = "ast/structs_enums.rs"]
mod structs_enums;

#[path = "ast/complex.rs"]
mod complex;

#[path = "ast/translation_unit.rs"]
mod translation_unit;
