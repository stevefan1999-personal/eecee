use eecee::{
    ast::*,
    indent_printer::{IndentContext, IndentDisplay, IndentedFormatter},
};
use internment::Intern;
use rpds::vector_sync;

#[derive(Debug, Clone)]
enum BrainfuckOp {
    MoveRight,
    MoveLeft,
    Increment,
    Decrement,
    Output,
    Input,
    LoopStart,
    LoopEnd,
}

fn parse_brainfuck(bf: &str) -> impl Iterator<Item = BrainfuckOp> {
    bf.chars().filter_map(|c| match c {
        '>' => Some(BrainfuckOp::MoveRight),
        '<' => Some(BrainfuckOp::MoveLeft),
        '+' => Some(BrainfuckOp::Increment),
        '-' => Some(BrainfuckOp::Decrement),
        '.' => Some(BrainfuckOp::Output),
        ',' => Some(BrainfuckOp::Input),
        '[' => Some(BrainfuckOp::LoopStart),
        ']' => Some(BrainfuckOp::LoopEnd),
        _ => None,
    })
}

fn brainfuck_to_c(bf: &str) -> TranslationUnit {
    let ptr_id = Intern::new(Identifier::try_from("ptr").unwrap());
    let ptr_expr = Intern::new(Expression::Identifier(ptr_id));
    let tape_id = Intern::new(Identifier::try_from("tape").unwrap());
    let tape_expr = Intern::new(Expression::Identifier(tape_id));

    let mut statements = vector_sync![];

    // Declare tape: char tape[30000] = {0};
    let tape_specifiers = SpecifierList {
        specifiers: vector_sync![Specifier::Type(TypeSpecifier::Char)],
    };
    let tape_declarator = Declarator {
        pointer: None,
        direct: DirectDeclarator::Array {
            declarator: Intern::new(DirectDeclarator::Identifier(Some(tape_id))),
            qualifiers: vector_sync![],
            size: ArraySize::Expression(Intern::new(Expression::Constant(Constant::Integer(
                Intern::new("30000".to_string()),
            )))),
        },
    };
    let tape_init = Initializer::List {
        items: vector_sync![DesignatedInitializer {
            designation: None,
            initializer: Intern::new(Initializer::Expression(Intern::new(Expression::Constant(
                Constant::Integer(Intern::new("0".to_string()))
            )))),
        }],
        trailing_comma: false,
    };
    let tape_decl = Declaration::Declaration {
        specifiers: tape_specifiers,
        declarators: vector_sync![InitDeclarator {
            declarator: tape_declarator,
            initializer: Some(tape_init),
        }],
    };
    let mut declarations = vector_sync![];
    declarations = declarations.push_back(tape_decl);

    // Declare ptr: char *ptr = tape;
    let ptr_specifiers = SpecifierList {
        specifiers: vector_sync![Specifier::Type(TypeSpecifier::Char)],
    };
    let ptr_declarator = Declarator {
        pointer: Some(Pointer {
            qualifiers: vector_sync![],
            next: None,
        }),
        direct: DirectDeclarator::Identifier(Some(ptr_id)),
    };
    let ptr_init = Initializer::Expression(tape_expr);
    let ptr_decl = Declaration::Declaration {
        specifiers: ptr_specifiers,
        declarators: vector_sync![InitDeclarator {
            declarator: ptr_declarator,
            initializer: Some(ptr_init),
        }],
    };
    declarations = declarations.push_back(ptr_decl);

    // Now, process BF commands
    let ops = parse_brainfuck(bf);
    let mut loop_stack = vector_sync![];
    for op in ops {
        statements = match op {
            BrainfuckOp::MoveRight => {
                statements.push_back(Statement::Expression(Expression::Unary {
                    op: UnaryOperator::Inc { post: false },
                    arg: ptr_expr,
                }))
            }
            BrainfuckOp::MoveLeft => {
                statements.push_back(Statement::Expression(Expression::Unary {
                    op: UnaryOperator::Dec { post: false },
                    arg: ptr_expr,
                }))
            }
            BrainfuckOp::Increment => {
                statements.push_back(Statement::Expression(Expression::Unary {
                    op: UnaryOperator::Inc { post: false },
                    arg: Intern::new(Expression::Unary {
                        op: UnaryOperator::Dereference,
                        arg: ptr_expr,
                    }),
                }))
            }
            BrainfuckOp::Decrement => {
                statements.push_back(Statement::Expression(Expression::Unary {
                    op: UnaryOperator::Dec { post: false },
                    arg: Intern::new(Expression::Unary {
                        op: UnaryOperator::Dereference,
                        arg: ptr_expr,
                    }),
                }))
            }
            BrainfuckOp::Output => statements.push_back(Statement::Expression(Expression::Call {
                func: Intern::new(Expression::Identifier(Intern::new(
                    Identifier::try_from("putchar").unwrap(),
                ))),
                args: Intern::new(Expression::Unary {
                    op: UnaryOperator::Dereference,
                    arg: ptr_expr,
                }),
            })),
            BrainfuckOp::Input => statements.push_back(Statement::Expression(Expression::Binary {
                left: Intern::new(Expression::Unary {
                    op: UnaryOperator::Dereference,
                    arg: ptr_expr,
                }),
                op: BinaryOperator::Assign,
                right: Intern::new(Expression::Call {
                    func: Intern::new(Expression::Identifier(Intern::new(
                        Identifier::try_from("getchar").unwrap(),
                    ))),
                    args: Intern::new(Expression::Factor(Intern::new(Expression::Constant(
                        Constant::Integer(Intern::new("0".to_string())),
                    )))),
                }),
            })),
            BrainfuckOp::LoopStart => {
                loop_stack.push_back_mut(statements);
                vector_sync![]
            }
            BrainfuckOp::LoopEnd => {
                if let Some(prev_statements) = loop_stack.last() {
                    let ret = prev_statements.push_back(Statement::While {
                        cond: Expression::Unary {
                            op: UnaryOperator::Dereference,
                            arg: ptr_expr,
                        },
                        body: Intern::new(Statement::Compound(CompoundStatement {
                            declarations: vector_sync![],
                            statements,
                        })),
                    });
                    loop_stack = loop_stack.drop_last().unwrap();
                    ret
                } else {
                    statements
                }
            }
        }
    }

    // Add return 0;
    statements = statements.push_back(Statement::Return {
        value: Some(Expression::Constant(Constant::Integer(Intern::new(
            "0".to_string(),
        )))),
    });

    let body = CompoundStatement {
        declarations,
        statements,
    };

    let main_func = FunctionDefinition {
        specifiers: SpecifierList {
            specifiers: vector_sync![Specifier::Type(TypeSpecifier::Int)],
        },
        declarator: Declarator {
            pointer: None,
            direct: DirectDeclarator::Function {
                declarator: Intern::new(DirectDeclarator::Identifier(Some(Intern::new(
                    Identifier::try_from("main").unwrap(),
                )))),
                params: ParameterTypeList {
                    parameters: vector_sync![],
                    variadic: false,
                },
            },
        },
        declarations: vector_sync![],
        body,
    };

    TranslationUnit {
        declarations: vector_sync![ExternalDeclaration::Function(main_func)],
    }
}

fn main() {
    // Prints "Hello World!" in Brainfuck
    let bf = "++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.>++.";
    let tu = brainfuck_to_c(bf);
    let printer = IndentContext::new("");
    let mut buffer = String::new();
    let mut f = IndentedFormatter::new_dyn(&mut buffer, printer);
    IndentDisplay::fmt(&tu, &mut f).unwrap();
    println!("{}", buffer);
}
