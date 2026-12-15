//! Syntax only. Block and property names acquire meaning in puppet-core.
use crate::span::{SourceId, Spanned};

#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub source: SourceId,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Declaration {
    Block(Spanned<Block>),
    Constant(Spanned<Constant>),
}

impl Document {
    /// Top-level blocks in source order, excluding constant definitions.
    pub fn blocks(&self) -> impl Iterator<Item = &Spanned<Block>> {
        self.declarations.iter().filter_map(|decl| match decl {
            Declaration::Block(block) => Some(block),
            Declaration::Constant(_) => None,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub kind: Spanned<String>,
    pub name: Option<Spanned<String>>,
    /// Source order and repeated properties are significant for diagnostics.
    pub body: Vec<Spanned<Item>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Block(Block),
    Property(Property),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Property {
    pub name: Spanned<String>,
    pub value: Spanned<Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Numeric literals retain the complete signed spelling until type conversion.
    Integer(String),
    Float(String),
    Identifier(String),
    Expression(Expression),
    String(String),
    Array(Vec<Spanned<Value>>),
    /// Three sRGB bytes decoded from a six-digit color literal.
    Color([u8; 3]),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Constant {
    pub name: Spanned<String>,
    pub value: Spanned<Expression>,
}

/// Postfix order keeps long operator chains flat, including during drop.
#[derive(Debug, Clone, PartialEq)]
pub struct Expression(pub(crate) Vec<Spanned<Term>>);

impl Expression {
    pub fn terms(&self) -> &[Spanned<Term>] {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Term {
    Number(String),
    Name(String),
    Negate,
    Binary(Operator),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}
