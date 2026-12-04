use std::fmt::{Display, Formatter, Result};

use crate::lexer::tokens::Token;

#[derive(Debug, PartialEq)]
pub enum Node {
    Function { name: String, body: Vec<BlockItem> },
}

impl Display for Node {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match &self {
            Node::Function { name, body } => write!(f, "fn {} {:?}", name, body),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum BlockItem {
    Statement(Statement),
    Declaration(Declaration),
}

impl Display for BlockItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Statement(statement) => write!(f, "{statement}"),
            Self::Declaration(declaration) => write!(f, "{declaration}"),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Declaration {
    pub name: String,
    pub init: Option<Expression>,
}

impl Display for Declaration {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{} {:?}", self.name, self.init)
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Statement {
    Return(Expression),
    Expression(Expression),
    Null,
}

impl Display for Statement {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Return(expr) => write!(f, "ret {expr}"),
            Self::Expression(expr) => write!(f, "expr {expr}"),
            Self::Null => write!(f, "null"),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Expression {
    Constant(i64),
    Var(String),
    Unary {
        operator: UnOp,
        direction: UnDirection,
        expression: Box<Expression>,
    },
    Binary {
        operator: BinOp,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    Assignment {
        left: Box<Expression>,
        right: Box<Expression>,
    },
}

impl Display for Expression {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Constant(integer) => write!(f, "{integer}"),
            Self::Var(var) => write!(f, "{var}"),
            Self::Unary {
                operator,
                direction,
                expression,
            } => match direction {
                UnDirection::Postfix => write!(f, "{}{}", expression, operator),
                UnDirection::Prefix => write!(f, "{}{}", operator, expression),
            },
            Self::Binary {
                operator,
                left,
                right,
            } => write!(f, "({} {} {})", operator, left, right),
            Self::Assignment { left, right } => write!(f, "({} {})", left, right),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum UnDirection {
    Postfix,
    Prefix,
}

#[derive(Debug, PartialEq, Clone)]
pub enum UnOp {
    Complement,
    Negate,
    Not,
    Increment,
    Decrement,
}

impl Display for UnOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Complement => write!(f, "~"),
            Self::Negate => write!(f, "-"),
            Self::Not => write!(f, "!"),
            Self::Increment => write!(f, "++"),
            Self::Decrement => write!(f, "--"),
        }
    }
}

impl TryFrom<&Token> for UnOp {
    type Error = String;

    fn try_from(value: &Token) -> std::result::Result<Self, Self::Error> {
        match value {
            Token::Tilde => Ok(Self::Complement),
            Token::Hyphen => Ok(Self::Negate),
            Token::Bang => Ok(Self::Not),
            Token::DoublePlus => Ok(Self::Increment),
            Token::DoubleHyphen => Ok(Self::Decrement),
            _ => Err(format!("{value} is an invalid unary operator")),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum BinOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    LShift,
    RShift,
    And,
    Or,
    Xor,
    DoubleAmpersand,
    DoublePipe,
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    AddAssign,
    SubtractAssign,
    MultiplyAssign,
    DivideAssign,
    RemainderAssign,
    AndAssign,
    OrAssign,
    XorAssign,
    LShiftAssign,
    RShiftAssign,
}

impl Display for BinOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Add => write!(f, "+"),
            Self::Subtract => write!(f, "-"),
            Self::Multiply => write!(f, "*"),
            Self::Divide => write!(f, "/"),
            Self::Remainder => write!(f, "%"),
            Self::LShift => write!(f, "<<"),
            Self::RShift => write!(f, ">>"),
            Self::And => write!(f, "&"),
            Self::Or => write!(f, "|"),
            Self::Xor => write!(f, "^"),
            Self::DoubleAmpersand => write!(f, "&&"),
            Self::DoublePipe => write!(f, "||"),
            Self::Equal => write!(f, "=="),
            Self::NotEqual => write!(f, "!="),
            Self::LessThan => write!(f, "<"),
            Self::LessThanOrEqual => write!(f, ">"),
            Self::GreaterThan => write!(f, "<="),
            Self::GreaterThanOrEqual => write!(f, ">="),
            Self::AddAssign => write!(f, "+="),
            Self::SubtractAssign => write!(f, "-="),
            Self::MultiplyAssign => write!(f, "*="),
            Self::DivideAssign => write!(f, "/="),
            Self::RemainderAssign => write!(f, "%="),
            Self::AndAssign => write!(f, "&="),
            Self::OrAssign => write!(f, "|="),
            Self::XorAssign => write!(f, "^="),
            Self::LShiftAssign => write!(f, "<<="),
            Self::RShiftAssign => write!(f, ">>="),
        }
    }
}

impl TryFrom<&Token> for BinOp {
    type Error = String;

    fn try_from(value: &Token) -> std::result::Result<Self, Self::Error> {
        match value {
            Token::Plus => Ok(Self::Add),
            Token::Hyphen => Ok(Self::Subtract),
            Token::Star => Ok(Self::Multiply),
            Token::ForwardSlash => Ok(Self::Divide),
            Token::Modulo => Ok(Self::Remainder),
            Token::LShift => Ok(Self::LShift),
            Token::RShift => Ok(Self::RShift),
            Token::Ampersand => Ok(Self::And),
            Token::Pipe => Ok(Self::Or),
            Token::Carrot => Ok(Self::Xor),
            Token::DoubleAmpersand => Ok(Self::DoubleAmpersand),
            Token::DoublePipe => Ok(Self::DoublePipe),
            Token::DoubleEqual => Ok(Self::Equal),
            Token::BangEqual => Ok(Self::NotEqual),
            Token::LessThan => Ok(Self::LessThan),
            Token::LessThanOrEqual => Ok(Self::LessThanOrEqual),
            Token::GreaterThan => Ok(Self::GreaterThan),
            Token::GreaterThanOrEqual => Ok(Self::GreaterThanOrEqual),
            Token::PlusEqual => Ok(Self::AddAssign),
            Token::MinusEqual => Ok(Self::SubtractAssign),
            Token::StarEqual => Ok(Self::MultiplyAssign),
            Token::ForwardSlashEqual => Ok(Self::DivideAssign),
            Token::ModuloEqual => Ok(Self::RemainderAssign),
            Token::AmpersandEqual => Ok(Self::AndAssign),
            Token::PipeEqual => Ok(Self::OrAssign),
            Token::CarrotEqual => Ok(Self::XorAssign),
            Token::LShiftEqual => Ok(Self::LShiftAssign),
            Token::RShiftEqual => Ok(Self::RShiftAssign),
            other => Err(format!("token {other} is an invalid binary operator")),
        }
    }
}
