use core::{
    fmt::{self, Display, Formatter, Write},
    str::FromStr,
};

use alloc::string::{String, ToString};
use derive_more::{AsMut, AsRef, Deref, DerefMut, Display, Error, From};
use internment::Intern;
use itertools::Itertools;
use rpds::VectorSync;
use typed_builder::TypedBuilder;
use unicode_id_start::{is_id_continue, is_id_start};

use crate::{
    indent_printer::{IndentContext, IndentDisplay, IndentedFormatter},
    misc::BufferedLastChar,
};

#[derive(Error, Debug, Clone, PartialEq, Eq, Display, From)]
pub enum IdentifierError {
    #[display("invalid identifier")]
    InvalidIdentifier,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, Deref, DerefMut, AsMut, AsRef)]
#[repr(transparent)]
pub struct Identifier(String);

impl Identifier {
    pub fn is_valid_identifier(s: &str) -> Result<(), IdentifierError> {
        let mut chars = s.chars();
        match chars.next() {
            Some(first)
                if (is_id_start(first) || first == '_' || first == '$')
                    && chars.all(|c| is_id_continue(c) || c == '$') =>
            {
                Ok(())
            }
            _ => Err(IdentifierError::InvalidIdentifier),
        }
    }
}

impl TryFrom<String> for Identifier {
    type Error = IdentifierError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Identifier::is_valid_identifier(&value).map(|_| Identifier(value))
    }
}

impl TryFrom<&str> for Identifier {
    type Error = IdentifierError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Identifier::from_str(value)
    }
}

impl FromStr for Identifier {
    type Err = IdentifierError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Identifier::is_valid_identifier(s).map(|_| Identifier(s.to_string()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct TranslationUnit {
    pub declarations: VectorSync<ExternalDeclaration>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExternalDeclaration {
    Function(FunctionDefinition),
    Declaration(Declaration),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Declaration {
    Declaration {
        specifiers: SpecifierList,
        declarators: VectorSync<InitDeclarator>,
    },
    StaticAssert(StaticAssertDeclaration),
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder, Display)]
#[display("{}", self.specifiers.iter().format(" "))]
pub struct SpecifierList {
    pub specifiers: VectorSync<Specifier>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct InitDeclarator {
    pub declarator: Declarator,
    pub initializer: Option<Initializer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct StaticAssertDeclaration {
    pub condition: Intern<Expression>,
    pub message: Intern<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum StorageClassSpecifier {
    #[display("typedef")]
    Typedef,
    #[display("extern")]
    Extern,
    #[display("static")]
    Static,
    #[display("_Thread_local")]
    ThreadLocal,
    #[display("auto")]
    Auto,
    #[display("register")]
    Register,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum TypeSpecifier {
    #[display("void")]
    Void,
    #[display("char")]
    Char,
    #[display("short")]
    Short,
    #[display("int")]
    Int,
    #[display("long")]
    Long,
    #[display("float")]
    Float,
    #[display("double")]
    Double,
    #[display("signed")]
    Signed,
    #[display("unsigned")]
    Unsigned,
    #[display("_Bool")]
    Bool,
    #[display("_Complex")]
    Complex,
    #[display("_Imaginary")]
    Imaginary,
    #[display("_Atomic{0}", _0)]
    Atomic(Intern<TypeName>),
    #[display("struct {0}", _0)]
    Struct(StructOrUnionSpecifier),
    #[display("union {0}", _0)]
    Union(StructOrUnionSpecifier),
    #[display("enum {0}", _0)]
    Enum(EnumSpecifier),
    TypedefName(Intern<Identifier>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum TypeQualifier {
    #[display("const")]
    Const,
    #[display("restrict")]
    Restrict,
    #[display("volatile")]
    Volatile,
    #[display("_Atomic")]
    Atomic,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum FunctionSpecifier {
    #[display("inline")]
    Inline,
    #[display("_Noreturn")]
    Noreturn,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum AlignmentSpecifier {
    #[display("_Alignas({})", _0)]
    Type(Intern<TypeName>),
    #[display("_Alignas({})", _0)]
    Expression(Intern<Expression>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum Specifier {
    StorageClass(StorageClassSpecifier),
    Type(TypeSpecifier),
    TypeQualifier(TypeQualifier),
    Function(FunctionSpecifier),
    Alignment(AlignmentSpecifier),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct StructOrUnionSpecifier {
    pub name: Option<Intern<Identifier>>,
    pub declarations: Option<VectorSync<StructDeclaration>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StructDeclaration {
    Declaration {
        specifiers: SpecifierList,
        declarators: VectorSync<StructDeclarator>,
    },
    AnonymousStructOrUnion(SpecifierList),
    StaticAssert(StaticAssertDeclaration),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StructDeclarator {
    Bitfield {
        width: Intern<Expression>,
    },
    Declarator {
        declarator: Declarator,
        bitfield_width: Option<Intern<Expression>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct EnumSpecifier {
    pub name: Option<Intern<Identifier>>,
    pub enumerators: Option<VectorSync<Enumerator>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct Enumerator {
    pub name: Intern<Identifier>,
    pub value: Option<Intern<Expression>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct Declarator {
    pub pointer: Option<Pointer>,
    pub direct: DirectDeclarator,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct Pointer {
    pub qualifiers: VectorSync<TypeQualifier>,
    pub next: Option<Intern<Pointer>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum DirectDeclarator {
    #[display("{0}", if let Some(_0) = _0 { _0 } else { "" })]
    Identifier(Option<Intern<Identifier>>),
    #[display("({0})", _0)]
    Declarator(Intern<Declarator>),
    #[display("{declarator}[{size}]")]
    Array {
        declarator: Intern<DirectDeclarator>,
        qualifiers: VectorSync<TypeQualifier>,
        size: ArraySize,
    },
    #[display("{declarator}({params})")]
    Function {
        declarator: Intern<DirectDeclarator>,
        params: ParameterTypeList,
    },
    #[display("{declarator}({})", identifiers.iter().format(", "))]
    OldStyleFunction {
        declarator: Intern<DirectDeclarator>,
        identifiers: VectorSync<Intern<Identifier>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum ArraySize {
    #[display("")]
    Unknown,
    #[display("*")]
    VariableLength,
    #[display("static {}", _0)]
    Static(Intern<Expression>),
    #[display("static {} {}", qualifiers.iter().format(" "), size)]
    StaticQualified {
        qualifiers: VectorSync<TypeQualifier>,
        size: Intern<Expression>,
    },
    Expression(Intern<Expression>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct ParameterTypeList {
    pub parameters: VectorSync<ParameterDeclaration>,
    pub variadic: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct ParameterDeclaration {
    pub specifiers: SpecifierList,
    pub declarator: Option<ParameterDeclarator>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ParameterDeclarator {
    Declarator(Declarator),
    Abstract(AbstractDeclarator),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct AbstractDeclarator {
    pub pointer: Option<Pointer>,
    pub direct: Option<DirectAbstractDeclarator>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DirectAbstractDeclarator {
    Declarator(Intern<AbstractDeclarator>),
    Array {
        declarator: Option<Intern<DirectAbstractDeclarator>>,
        qualifiers: VectorSync<TypeQualifier>,
        size: ArraySize,
    },
    Function {
        declarator: Option<Intern<DirectAbstractDeclarator>>,
        params: Option<ParameterTypeList>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct TypeName {
    pub specifiers: SpecifierList,
    pub declarator: Option<AbstractDeclarator>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Initializer {
    Expression(Intern<Expression>),
    List {
        items: VectorSync<DesignatedInitializer>,
        trailing_comma: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct DesignatedInitializer {
    pub designation: Option<Designation>,
    pub initializer: Intern<Initializer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder, Display)]
#[display("{} = ", self.designators.iter().format(""))]
pub struct Designation {
    pub designators: VectorSync<Designator>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum Designator {
    #[display("[{0}]", _0)]
    Index(Intern<Expression>),
    #[display(".{0}", _0)]
    Field(Intern<String>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct FunctionDefinition {
    pub specifiers: SpecifierList,
    pub declarator: Declarator,
    pub declarations: VectorSync<Declaration>,
    pub body: CompoundStatement,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum Constant {
    Integer(Intern<String>),
    #[display("'{0}'", _0)]
    Character(Intern<String>),
    Floating(Intern<String>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum StringLiteral {
    #[display(r#""{0}""#, _0)]
    String(Intern<String>),
    #[display("__func__")]
    FuncName,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder, Display)]
#[display("_Generic({}, {})", self.expression, self.associations.iter().format(", "))]
pub struct GenericSelection {
    pub expression: Intern<Expression>,
    pub associations: VectorSync<GenericAssociation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum GenericAssociation {
    #[display("{type_name}: {expression}")]
    Type {
        type_name: Intern<TypeName>,
        expression: Intern<Expression>,
    },
    #[display("default: {0}", _0)]
    Default(Intern<Expression>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum BinaryOperator {
    #[display("+")]
    Add,
    #[display("-")]
    Sub,
    #[display("*")]
    Mul,
    #[display("/")]
    Div,
    #[display("%")]
    Mod,
    #[display("&")]
    And,
    #[display("&&")]
    LogicalAnd,
    #[display("|")]
    Or,
    #[display("||")]
    LogicalOr,
    #[display("^")]
    Xor,
    #[display("~")]
    Not,
    #[display("!")]
    LogicalNot,
    #[display("++")]
    Inc,
    #[display("--")]
    Dec,
    #[display("==")]
    Eq,
    #[display("!=")]
    Ne,
    #[display("<")]
    Lt,
    #[display(">")]
    Gt,
    #[display("<=")]
    Le,
    #[display(">=")]
    Ge,
    #[display("<<")]
    Shl,
    #[display(">>")]
    Shr,
    #[display("=")]
    Assign,
    #[display("+=")]
    AddAssign,
    #[display("-=")]
    SubAssign,
    #[display("*=")]
    MulAssign,
    #[display("/=")]
    DivAssign,
    #[display("%=")]
    ModAssign,
    #[display("&=")]
    AndAssign,
    #[display("|=")]
    OrAssign,
    #[display("^=")]
    XorAssign,
    #[display("<<=")]
    ShlAssign,
    #[display(">>=")]
    ShrAssign,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub enum UnaryOperator {
    #[display("+")]
    Pos,
    #[display("-")]
    Neg,
    #[display("*")]
    Dereference,
    #[display("&")]
    Reference,
    #[display("~")]
    Not,
    #[display("!")]
    LNot,
    #[display("++")]
    Inc { post: bool },
    #[display("--")]
    Dec { post: bool },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, TypedBuilder)]
pub struct CompoundStatement {
    pub declarations: VectorSync<Declaration>,
    pub statements: VectorSync<Statement>,
}

impl IndentDisplay for CompoundStatement {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        writeln!(f.indented()?, "{{")?;

        let mut indented = f.indent(1);
        for decl in &self.declarations {
            IndentDisplay::fmt(decl, &mut indented)?;
        }
        for stmt in &self.statements {
            IndentDisplay::fmt(stmt, &mut indented)?;
        }
        writeln!(f.indented()?, "}}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ForInit {
    Expression(Expression),
    Declaration(Declaration),
}

impl Display for ForInit {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ForInit::Expression(expr) => Display::fmt(expr, f),
            ForInit::Declaration(dec) => {
                // Format declaration inline for for-loop init
                match dec {
                    Declaration::Declaration {
                        specifiers,
                        declarators,
                    } => {
                        write!(f, "{specifiers}")?;
                        if !declarators.is_empty() {
                            write!(
                                f,
                                " {}",
                                declarators.iter().format_with(", ", |decl, fmt| {
                                    fmt(&decl.declarator)?;
                                    if let Some(init) = &decl.initializer {
                                        fmt(&format_args!(" = {init}"))
                                    } else {
                                        Ok(())
                                    }
                                })
                            )?;
                        }
                        Ok(())
                    }
                    Declaration::StaticAssert(sa) => {
                        write!(f, "_Static_assert({}, {})", sa.condition, sa.message)
                    }
                    Declaration::Empty => Ok(()),
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Statement {
    Compound(CompoundStatement),
    Expression(Expression),
    Return {
        value: Option<Expression>,
    },
    If {
        cond: Expression,
        then_branch: Intern<Statement>,
        else_branch: Option<Intern<Statement>>,
    },
    While {
        cond: Expression,
        body: Intern<Statement>,
    },
    For {
        init: Option<ForInit>,
        cond: Option<Expression>,
        update: Option<Expression>,
        body: Intern<Statement>,
    },
    DoWhile {
        body: Intern<Statement>,
        cond: Expression,
    },
    Switch {
        cond: Expression,
        body: Intern<Statement>,
    },
    Case {
        expr: Expression,
        stmt: Intern<Statement>,
    },
    Default(Intern<Statement>),
    Label {
        label: Intern<Identifier>,
        stmt: Intern<Statement>,
    },
    Goto(Intern<Identifier>),
    Break,
    Continue,
}

impl IndentDisplay for Statement {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        match self {
            Statement::Expression(expr) => writeln!(f.indented()?, "{expr};"),
            Statement::Return { value } => {
                if let Some(v) = value {
                    writeln!(f.indented()?, "return {v};")
                } else {
                    writeln!(f.indented()?, "return;")
                }
            }
            Statement::If {
                cond,
                then_branch,
                else_branch,
            } => {
                write!(f.indented()?, "if ({cond}) ")?;
                IndentDisplay::fmt(then_branch.as_ref(), f)?;
                if let Some(else_branch) = else_branch {
                    write!(f.indented()?, "else ")?;
                    IndentDisplay::fmt(else_branch.as_ref(), f)?;
                }
                Ok(())
            }
            Statement::While { cond, body } => {
                write!(f.indented()?, "while ({cond}) ")?;
                IndentDisplay::fmt(body.as_ref(), f)
            }
            Statement::For {
                init,
                cond,
                update,
                body,
            } => {
                write!(f.indented()?, "for (")?;
                if let Some(init) = init {
                    write!(f, "{init}")?;
                }
                write!(f, "; ")?;
                if let Some(cond) = cond {
                    write!(f, "{cond}")?;
                }
                write!(f, "; ")?;
                if let Some(update) = update {
                    write!(f, "{update}")?;
                }
                write!(f, ") ")?;
                IndentDisplay::fmt(body.as_ref(), f)
            }
            Statement::DoWhile { body, cond } => {
                write!(f.indented()?, "do ")?;
                IndentDisplay::fmt(body.as_ref(), f)?;
                writeln!(f.indented()?, "while ({cond});")
            }
            Statement::Switch { cond, body } => {
                writeln!(f.indented()?, "switch ({cond})")?;
                IndentDisplay::fmt(body.as_ref(), f)
            }
            Statement::Case { expr, stmt } => {
                write!(f.indented()?, "case {expr}: ")?;
                IndentDisplay::fmt(stmt.as_ref(), f)
            }
            Statement::Default(stmt) => {
                write!(f.indented()?, "default: ")?;
                IndentDisplay::fmt(stmt.as_ref(), f)
            }
            Statement::Label { label, stmt } => {
                write!(f.indented()?, "{label}: ")?;
                IndentDisplay::fmt(stmt.as_ref(), f)
            }
            Statement::Goto(name) => writeln!(f.indented()?, "goto {name};"),
            Statement::Break => writeln!(f.indented()?, "break;"),
            Statement::Continue => writeln!(f.indented()?, "continue;"),
            Statement::Compound(compound) => IndentDisplay::fmt(compound, f),
        }
    }
}

impl Display for Statement {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let printer = IndentContext::new("    ");
        let mut indented = IndentedFormatter::new_dyn(f, printer);
        IndentDisplay::fmt(self, &mut indented)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Expression {
    Identifier(Intern<Identifier>),
    Constant(Constant),
    StringLiteral(StringLiteral),
    Generic(GenericSelection),

    Any(Intern<String>),

    Comma(VectorSync<Expression>),
    Factor(Intern<Expression>),

    Call {
        func: Intern<Expression>,
        args: Intern<Expression>,
    },

    Unary {
        op: UnaryOperator,
        arg: Intern<Expression>,
    },
    Binary {
        left: Intern<Expression>,
        op: BinaryOperator,
        right: Intern<Expression>,
    },
    Ternary {
        cond: Intern<Expression>,
        then_branch: Intern<Expression>,
        else_branch: Intern<Expression>,
    },

    Member {
        object: Intern<Expression>,
        field: Intern<String>,
    },
    PtrMember {
        object: Intern<Expression>,
        field: Intern<String>,
    },

    Cast {
        type_name: Intern<TypeName>,
        expr: Intern<Expression>,
    },

    ArrayAccess {
        expr: Intern<Expression>,
        index: Intern<Expression>,
    },

    SizeofExpr(Intern<Expression>),
    SizeofType(Intern<TypeName>),
    AlignofType(Intern<TypeName>),

    CompoundLiteral {
        type_name: Intern<TypeName>,
        initializer: Intern<Initializer>,
    },
}

impl Display for Expression {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Expression::Identifier(name) => write!(f, "{name}"),
            Expression::Constant(c) => Display::fmt(c, f),
            Expression::StringLiteral(s) => Display::fmt(s, f),
            Expression::Generic(g) => Display::fmt(g, f),
            Expression::Any(name) => write!(f, "{name}"),
            Expression::Comma(exprs) => write!(f, "{}", exprs.iter().format(", ")),
            Expression::Factor(expr) => write!(f, "({expr})"),
            Expression::Call { func, args } => write!(f, "{func}({args})"),
            Expression::Unary { op, arg } => match op {
                UnaryOperator::Inc { post } | UnaryOperator::Dec { post } if *post => {
                    write!(f, "{arg}{op}")
                }
                _ => write!(f, "{op}{arg}"),
            },
            Expression::Binary { left, op, right } => write!(f, "{left} {op} {right}"),
            Expression::Ternary {
                cond,
                then_branch,
                else_branch,
            } => write!(f, "{cond} ? {then_branch} : {else_branch}"),
            Expression::Member { object, field } => write!(f, "{object}.{field}"),
            Expression::PtrMember { object, field } => write!(f, "{object}->{field}"),
            Expression::Cast { type_name, expr } => write!(f, "({type_name}){expr}"),
            Expression::ArrayAccess { expr: array, index } => write!(f, "{array}[{index}]"),
            Expression::SizeofExpr(expr) => write!(f, "sizeof {expr}"),
            Expression::SizeofType(type_name) => write!(f, "sizeof({type_name})"),
            Expression::AlignofType(type_name) => write!(f, "_Alignof({type_name})"),
            Expression::CompoundLiteral {
                type_name,
                initializer,
            } => {
                write!(f, "({type_name}){initializer}")
            }
        }
    }
}

impl Display for TypeName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.specifiers)?;
        if let Some(declarator) = &self.declarator {
            write!(f, " {declarator}")?;
        }
        Ok(())
    }
}

impl IndentDisplay for StructOrUnionSpecifier {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        if let Some(name) = &self.name {
            write!(f, "{name}")?;
        }
        if let Some(decls) = &self.declarations {
            writeln!(f)?;
            writeln!(f.indented()?, "{{")?;
            let mut indented = f.indent(1);
            for decl in decls {
                IndentDisplay::fmt(decl, &mut indented)?;
            }
            writeln!(f.indented()?, "}}")?;
        }
        Ok(())
    }
}

impl IndentDisplay for StructDeclaration {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        match self {
            StructDeclaration::Declaration {
                specifiers,
                declarators,
            } => {
                for decl in declarators {
                    writeln!(f.indented()?, "{specifiers} {decl};")?;
                }
                Ok(())
            }
            StructDeclaration::AnonymousStructOrUnion(specs) => {
                writeln!(f.indented()?, "{specs};")
            }
            StructDeclaration::StaticAssert(sa) => {
                writeln!(
                    f.indented()?,
                    "_Static_assert({}, {});",
                    sa.condition,
                    sa.message
                )
            }
        }
    }
}

impl Display for StructDeclarator {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            StructDeclarator::Bitfield { width } => {
                write!(f, ": {width}")
            }
            StructDeclarator::Declarator {
                declarator,
                bitfield_width,
            } => {
                Display::fmt(declarator, f)?;
                if let Some(width) = bitfield_width {
                    write!(f, " : {width}")?;
                }
                Ok(())
            }
        }
    }
}

impl IndentDisplay for EnumSpecifier {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        if let Some(name) = &self.name {
            write!(f, "{name}")?;
        }
        if let Some(enumerators) = &self.enumerators {
            writeln!(f, " {{")?;
            let mut indented = f.indent(1);
            for (i, enumerator) in enumerators.iter().enumerate() {
                write!(indented.indented()?, "{enumerator}")?;
                if i < enumerators.len() - 1 {
                    writeln!(indented, ",")?;
                } else {
                    writeln!(indented)?;
                }
            }
            write!(f.indented()?, "}}")?;
        }
        Ok(())
    }
}

impl Display for StructOrUnionSpecifier {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        IndentDisplay::fmt(
            self,
            &mut IndentedFormatter::new_dyn(f, IndentContext::new("    ")),
        )
    }
}

impl Display for StructDeclaration {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        IndentDisplay::fmt(
            self,
            &mut IndentedFormatter::new_dyn(f, IndentContext::new("    ")),
        )
    }
}

impl Display for EnumSpecifier {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        IndentDisplay::fmt(
            self,
            &mut IndentedFormatter::new_dyn(f, IndentContext::new("    ")),
        )
    }
}

impl Display for Enumerator {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let name = &self.name;
        write!(f, "{name}")?;
        if let Some(value) = &self.value {
            write!(f, " = {value}")?;
        }
        Ok(())
    }
}

impl Display for Initializer {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Initializer::Expression(expr) => Display::fmt(expr, f),
            Initializer::List {
                items,
                trailing_comma,
            } => {
                write!(f, "{{ {}", items.iter().format(", "))?;
                if *trailing_comma && !items.is_empty() {
                    write!(f, ",")?;
                }
                write!(f, " }}")
            }
        }
    }
}

impl Display for DesignatedInitializer {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if let Some(designation) = &self.designation {
            write!(f, "{designation}")?;
        }
        write!(f, "{}", self.initializer)
    }
}

impl IndentDisplay for TranslationUnit {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        for decl in &self.declarations {
            IndentDisplay::fmt(decl, f)?;
        }
        Ok(())
    }
}

impl IndentDisplay for ExternalDeclaration {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        match self {
            ExternalDeclaration::Function(func) => IndentDisplay::fmt(func, f),
            ExternalDeclaration::Declaration(decl) => IndentDisplay::fmt(decl, f),
        }
    }
}

impl IndentDisplay for FunctionDefinition {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        write!(f.indented()?, "{} ", self.specifiers)?;

        match &self.declarator.direct {
            DirectDeclarator::Identifier(_) => {
                write!(f, "{}()", self.declarator)?;
            }
            _ => {
                write!(f, "{}", self.declarator)?;
            }
        }

        if !self.declarations.is_empty() {
            writeln!(f)?;
            for decl in &self.declarations {
                IndentDisplay::fmt(decl, f)?;
            }
        }

        writeln!(f)?;
        IndentDisplay::fmt(&self.body, f)
    }
}

impl IndentDisplay for Declaration {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        match self {
            Declaration::Declaration {
                specifiers,
                declarators,
            } => {
                // Write specifiers while buffering the last character
                let mut indented = f.indented()?;
                let mut buffered = BufferedLastChar::new(&mut indented);
                write!(buffered, "{specifiers}")?;

                // If specifiers end with newline, strip it so declarators continue on same line
                if buffered.last_char() == Some('\n') {
                    buffered.trim_if_newline();
                }

                // Flush the buffered content
                buffered.finish()?;

                if !declarators.is_empty() {
                    write!(
                        f,
                        " {}",
                        declarators.iter().format_with(", ", |decl, f| {
                            f(&decl.declarator)?;
                            if let Some(init) = &decl.initializer {
                                f(&format_args!(" = {init}"))
                            } else {
                                Ok(())
                            }
                        })
                    )?;
                }
                writeln!(f, ";")
            }
            Declaration::StaticAssert(sa) => {
                let condition = &sa.condition;
                let message = &sa.message;
                writeln!(f.indented()?, "_Static_assert({condition}, {message});")
            }
            Declaration::Empty => writeln!(f.indented()?, ";"),
        }
    }
}

impl IndentDisplay for Initializer {
    fn fmt(&self, f: &mut IndentedFormatter<'_>) -> fmt::Result {
        match self {
            Initializer::Expression(expr) => write!(f, "{expr}"),
            Initializer::List {
                items,
                trailing_comma,
            } => {
                writeln!(f, "{{")?;
                let mut indented = f.indent(1);

                write!(indented.indented()?, "{}", items.iter().format(", "))?;

                // Handle empty initializer list with trailing comma (e.g., "{ , }")
                if *trailing_comma && items.is_empty() {
                    writeln!(indented)?;
                }

                write!(f.indented()?, "}}")
            }
        }
    }
}

impl Display for Declarator {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if let Some(ptr) = &self.pointer {
            match &self.direct {
                DirectDeclarator::Function { declarator, params } => match declarator.as_ref() {
                    DirectDeclarator::Declarator(inner) => {
                        write!(f, "({ptr}{})({params})", inner.direct)
                    }
                    _ => {
                        write!(f, "({ptr}{declarator})({params})")
                    }
                },
                DirectDeclarator::Array {
                    declarator,
                    qualifiers: _,
                    size,
                } => {
                    write!(f, "({ptr}{declarator})[{size}]")
                }
                _ => {
                    write!(f, "{ptr}{}", self.direct)
                }
            }
        } else {
            write!(f, "{}", self.direct)
        }
    }
}

impl Display for Pointer {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "*")?;

        if !self.qualifiers.is_empty() {
            write!(f, " {}", self.qualifiers.iter().format(" "))?;
        }

        if let Some(next) = &self.next {
            Display::fmt(next, f)?;
        }

        Ok(())
    }
}

impl Display for ParameterTypeList {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.parameters.iter().format(", "))?;

        if self.variadic {
            if !self.parameters.is_empty() {
                write!(f, ", ")?;
            }
            write!(f, "...")?;
        }

        Ok(())
    }
}

impl Display for ParameterDeclaration {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.specifiers, f)?;

        if let Some(decl) = &self.declarator {
            write!(f, " ")?;
            match decl {
                ParameterDeclarator::Declarator(d) => Display::fmt(d, f)?,
                ParameterDeclarator::Abstract(a) => Display::fmt(a, f)?,
            }
        }

        Ok(())
    }
}

impl Display for AbstractDeclarator {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if let Some(ptr) = &self.pointer {
            Display::fmt(ptr, f)?;
        }

        if let Some(direct) = &self.direct {
            Display::fmt(direct, f)?;
        }

        Ok(())
    }
}

impl Display for DirectAbstractDeclarator {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            DirectAbstractDeclarator::Declarator(decl) => write!(f, "({decl})"),
            DirectAbstractDeclarator::Array {
                declarator,
                qualifiers: _,
                size,
            } => {
                if let Some(decl) = declarator {
                    Display::fmt(decl, f)?;
                }
                write!(f, "[{size}]")
            }
            DirectAbstractDeclarator::Function { declarator, params } => {
                if let Some(decl) = declarator {
                    Display::fmt(decl, f)?;
                }
                write!(f, "(")?;
                if let Some(p) = params {
                    Display::fmt(p, f)?;
                }
                write!(f, ")")
            }
        }
    }
}
