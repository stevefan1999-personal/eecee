use eecee::ast::*;

enum Opcode {
    Nop,
    Push(usize),
    Pop,
    Add,
    Sub,
    Mul,
    Div,
    Print,
    Halt,
}

// print(((0 + 1) * 2) / 1 - 1)
const BYTECODES: &[Opcode] = &[
    Opcode::Push(0), // [0]
    Opcode::Push(1), // [0, 1]
    Opcode::Add,     // [1]
    Opcode::Push(2), // [1, 2]
    Opcode::Mul,     // [2]
    Opcode::Print,   // print(2)
    Opcode::Push(1), // [2, 1]
    Opcode::Div,     // [2]
    Opcode::Push(1), // [2, 1]
    Opcode::Sub,     // [1]
    Opcode::Halt,
];

fn main() {
    let mut stack = vec![];
    for opcode in BYTECODES {
        match opcode {
            Opcode::Nop => {}
            Opcode::Push(value) => stack.push(Expression::Constant(Constant::Integer(
                value.to_string().into(),
            ))),
            Opcode::Pop => {
                stack.pop();
            }
            Opcode::Add => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(Expression::Binary {
                    op: BinaryOperator::Add,
                    left: a.into(),
                    right: b.into(),
                });
            }
            Opcode::Sub => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(Expression::Binary {
                    op: BinaryOperator::Sub,
                    left: a.into(),
                    right: b.into(),
                });
            }
            Opcode::Mul => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(Expression::Binary {
                    op: BinaryOperator::Mul,
                    left: a.into(),
                    right: b.into(),
                });
            }
            Opcode::Div => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(Expression::Binary {
                    op: BinaryOperator::Div,
                    left: a.into(),
                    right: b.into(),
                });
            }
            Opcode::Print => {
                let value = stack.last().unwrap();
                println!("{}", value);
            }
            Opcode::Halt => break,
        }
    }
    println!("Final stack: {}", stack[0]);
}
