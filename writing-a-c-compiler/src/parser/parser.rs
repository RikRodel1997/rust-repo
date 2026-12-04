use std::collections::HashMap;
use std::panic::Location;
use std::{iter::Peekable, slice::Iter};

use crate::lexer::tokens::Token;
use crate::parser::ast::*;

pub struct Parser<'a> {
    pub tokens: Peekable<Iter<'a, Token>>,
    pub variable_map: HashMap<String, String>,
    pub variable_count: HashMap<String, i32>,
    pub last_variable: Option<String>,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a Vec<Token>) -> Self {
        Self {
            tokens: tokens.iter().peekable(),
            variable_map: HashMap::new(),
            variable_count: HashMap::new(),
            last_variable: None,
        }
    }

    pub fn parse(&mut self) -> Result<Node, String> {
        self.expect(Token::Int)?;
        self.expect(Token::Identifier("main".into()))?;
        self.expect(Token::OpenParen)?;
        self.expect(Token::Void)?;
        self.expect(Token::CloseParen)?;
        self.expect(Token::OpenBrace)?;

        let mut block_items = Vec::new();

        while let Some(token) = self.peek() {
            if let Token::CloseBrace = token {
                self.expect(Token::CloseBrace)?;
                break;
            }

            let block_item = self.parse_block_item()?;

            block_items.push(block_item);
        }

        let body = self.resolve(block_items)?;

        Ok(Node::Function {
            name: "main".into(),
            body,
        })
    }

    fn resolve(&mut self, block_items: Vec<BlockItem>) -> Result<Vec<BlockItem>, String> {
        let mut resolved = Vec::new();

        for block_item in block_items.iter() {
            let resolved_item = match block_item {
                BlockItem::Declaration(declaration) => self.resolve_declaration(declaration)?,
                BlockItem::Statement(statement) => match statement {
                    Statement::Expression(expression) => BlockItem::Statement(
                        Statement::Expression(self.resolve_expression(expression)?),
                    ),
                    Statement::Return(expression) => BlockItem::Statement(Statement::Return(
                        self.resolve_expression(expression)?,
                    )),
                    Statement::Null => BlockItem::Statement(Statement::Null),
                },
            };
            resolved.push(resolved_item);
        }

        let last = resolved
            .iter()
            .last()
            .expect("expected at least one block item");

        if let &BlockItem::Statement(Statement::Return(_)) = last {
            return Ok(resolved);
        } else {
            if let Some(ref variable) = self.last_variable {
                resolved.push(BlockItem::Statement(Statement::Return(Expression::Var(
                    variable.clone(),
                ))));
                return Ok(resolved);
            }
            resolved.push(BlockItem::Statement(Statement::Return(
                Expression::Constant(0),
            )));
            return Ok(resolved);
        }
    }

    fn resolve_declaration(&mut self, declaration: &Declaration) -> Result<BlockItem, String> {
        let name = declaration.name.clone();

        if self.variable_map.contains_key(&name) {
            return Err(format!("{name} has already been declared"));
        }

        let unique_name = self.make_temporary(name.clone());
        self.variable_map.insert(name, unique_name.clone());

        let init = match &declaration.init {
            Some(init) => Some(self.resolve_expression(&init)?),
            None => None,
        };

        Ok(BlockItem::Declaration(Declaration {
            name: unique_name,
            init,
        }))
    }

    fn resolve_expression(&mut self, expression: &Expression) -> Result<Expression, String> {
        match expression {
            Expression::Var(name) => {
                let unique_name = match self.variable_map.get(name) {
                    Some(name) => name,
                    None => {
                        return Err(format!(
                            "resolver expected {name} to be a known variable while resolving expression"
                        ));
                    }
                };

                Ok(Expression::Var(unique_name.clone()))
            }
            Expression::Assignment { left, right } => Ok(Expression::Assignment {
                left: Box::new(self.resolve_expression(left)?),
                right: Box::new(self.resolve_expression(right)?),
            }),
            Expression::Binary {
                operator,
                left,
                right,
            } => Ok(Expression::Binary {
                operator: operator.clone(),
                left: Box::new(self.resolve_expression(left)?),
                right: Box::new(self.resolve_expression(right)?),
            }),
            Expression::Unary {
                operator,
                direction,
                expression,
            } => Ok(Expression::Unary {
                operator: operator.clone(),
                direction: direction.clone(),
                expression: Box::new(self.resolve_expression(expression)?),
            }),
            Expression::Constant(constant) => Ok(Expression::Constant(*constant)),
        }
    }

    fn make_temporary(&mut self, name: String) -> String {
        let count = self.variable_count.get(&name).unwrap_or(&0);
        let unique = format!("{name}.{count}");
        self.variable_count.insert(name, *count + 1);
        self.last_variable = Some(unique.clone());
        unique
    }

    fn peek(&mut self) -> Option<&&'a Token> {
        self.tokens.peek()
    }

    fn take(&mut self) -> Option<&'a Token> {
        self.tokens.next()
    }

    fn parse_block_item(&mut self) -> Result<BlockItem, String> {
        let token = self.peek().expect("expected token in parse_block_item");
        match token {
            Token::Int => Ok(BlockItem::Declaration(self.parse_declaration()?)),
            _ => Ok(BlockItem::Statement(self.parse_statement()?)),
        }
    }

    fn parse_declaration(&mut self) -> Result<Declaration, String> {
        self.expect(Token::Int)?;

        let name = self.parse_identifier()?;

        let token = self
            .take()
            .expect("expected token after identifier in parse_declaration");

        let declaration = match token {
            Token::SemiColon => Ok(Declaration { name, init: None }),
            Token::Equal => {
                let declaration = Ok(Declaration {
                    name,
                    init: Some(self.parse_expression(0)?),
                });
                self.expect(Token::SemiColon)?;
                declaration
            }
            _ => Err(format!("unknown token in declaration: {token}")),
        };

        declaration
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        let token = self.peek().expect("expected token in parse_statement");

        let statement = match token {
            Token::Return => {
                self.expect(Token::Return)?;

                let expr = self.parse_expression(0)?;

                self.expect(Token::SemiColon)?;
                self.expect(Token::CloseBrace)?;

                Ok(Statement::Return(expr))
            }
            Token::DoubleHyphen | Token::DoublePlus => {
                let expr = Statement::Expression(self.parse_expression(0)?);

                Ok(expr)
            }
            Token::Identifier(_) => Ok(Statement::Expression(self.parse_expression(0)?)),
            Token::SemiColon => {
                self.expect(Token::SemiColon)?;

                Ok(Statement::Null)
            }
            _ => return Err(format!("unknown token in statement: {token}")),
        };

        statement
    }

    fn parse_expression(&mut self, min_precedence: i8) -> Result<Expression, String> {
        let mut left = Box::new(self.parse_factor()?);
        println!("left {:?}", left);

        while let Some(token) = self.peek() {
            println!("token {token}");
            let token_precedence = Self::precedence(token);

            if token_precedence > min_precedence {
                match token {
                    Token::Equal => {
                        self.expect(Token::Equal)?;

                        let right = Box::new(self.parse_expression(token_precedence)?);

                        self.expect(Token::SemiColon)?;

                        left = Box::new(Expression::Assignment { left, right });
                    }
                    Token::PlusEqual
                    | Token::MinusEqual
                    | Token::StarEqual
                    | Token::ForwardSlashEqual
                    | Token::ModuloEqual
                    | Token::AmpersandEqual
                    | Token::PipeEqual
                    | Token::CarrotEqual
                    | Token::LShiftEqual
                    | Token::RShiftEqual => {
                        let operator = BinOp::try_from(
                            self.take().expect("expected binary operator in expression"),
                        )?;

                        let right = Box::new(self.parse_expression(token_precedence + 1)?);

                        self.expect(Token::SemiColon)?;

                        left = Box::new(Expression::Binary {
                            operator,
                            left,
                            right,
                        });
                    }
                    _ => {
                        let operator = BinOp::try_from(
                            self.take().expect("expected binary operator in expression"),
                        )?;

                        println!("operator {operator}");

                        let right = Box::new(self.parse_expression(token_precedence + 1)?);
                        left = Box::new(Expression::Binary {
                            operator,
                            left,
                            right,
                        });
                    }
                }
            } else {
                break;
            }
        }

        Ok(*left)
    }

    fn parse_factor(&mut self) -> Result<Expression, String> {
        let token = self.take().expect("expected token in parse_factor");
        println!("parse_factor token {token}");

        match token {
            Token::Constant(constant) => {
                let next = self.peek().expect("expected token after constant");
                let factor = match next {
                    Token::Hyphen
                    | Token::Tilde
                    | Token::Bang
                    | Token::DoubleHyphen
                    | Token::DoublePlus => {
                        let operator = UnOp::try_from(token)?;
                        let expression = Box::new(self.parse_factor()?);

                        let unary = Ok(Expression::Unary {
                            operator,
                            direction: UnDirection::Prefix,
                            expression,
                        });

                        self.expect(Token::SemiColon)?;

                        unary
                    }
                    _ => Ok(Expression::Constant(*constant)),
                };

                factor
            }
            Token::Hyphen
            | Token::Tilde
            | Token::Bang
            | Token::DoubleHyphen
            | Token::DoublePlus => {
                let operator = UnOp::try_from(token)?;

                let expression = Box::new(self.parse_factor()?);

                let unary = Ok(Expression::Unary {
                    operator,
                    direction: UnDirection::Prefix,
                    expression,
                });

                unary
            }
            Token::OpenParen => {
                let expression = self.parse_expression(0)?;
                self.expect(Token::CloseParen)?;
                Ok(expression)
            }
            Token::Identifier(identifier) => {
                let next = self.peek().expect("expected token after identifier");

                let factor = match next {
                    Token::DoubleHyphen | Token::DoublePlus => {
                        let next = self.take().unwrap();
                        let operator = UnOp::try_from(next)?;

                        let expr = Ok(Expression::Unary {
                            operator,
                            direction: UnDirection::Postfix,
                            expression: Box::new(Expression::Var(identifier.into())),
                        });

                        self.expect(Token::SemiColon)?;

                        expr
                    }
                    _ => Ok(Expression::Var(identifier.clone())),
                };

                factor
            }
            _ => Err(format!("unknown token in expression {}", token)),
        }
    }

    fn parse_identifier(&mut self) -> Result<String, String> {
        let token = self.take().expect("expected token in parse_identifier");

        match token {
            Token::Identifier(ident) => Ok(ident.into()),
            other => Err(format!("{other} is not an identifier")),
        }
    }

    #[track_caller]
    fn expect(&mut self, expected: Token) -> Result<(), String> {
        let token = self.take().expect("expected a token, found None");
        if *token != expected {
            let loc = Location::caller();
            Err(format!(
                "line {}: expected {}, found {}",
                loc.line(),
                expected,
                token
            ))
        } else {
            Ok(())
        }
    }

    fn precedence(token: &'a Token) -> i8 {
        match token {
            Token::Star | Token::ForwardSlash | Token::Modulo => 100,
            Token::Plus | Token::Hyphen => 95,
            Token::LShift | Token::RShift => 85,
            Token::Ampersand => 80,
            Token::Carrot => 75,
            Token::Pipe => 70,
            Token::LessThan
            | Token::LessThanOrEqual
            | Token::GreaterThan
            | Token::GreaterThanOrEqual => 65,
            Token::DoubleEqual | Token::BangEqual => 60,
            Token::DoubleAmpersand => 10,
            Token::DoublePipe => 5,
            Token::Equal
            | Token::PlusEqual
            | Token::MinusEqual
            | Token::StarEqual
            | Token::ForwardSlashEqual
            | Token::ModuloEqual
            | Token::AmpersandEqual
            | Token::PipeEqual
            | Token::CarrotEqual
            | Token::LShiftEqual
            | Token::RShiftEqual => 1,
            _ => -1,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::lexer::Lexer;

    use super::*;

    fn expected(body: Vec<BlockItem>) -> Node {
        Node::Function {
            name: "main".into(),
            body,
        }
    }

    fn binary(operator: BinOp, left: Expression, right: Expression) -> Expression {
        Expression::Binary {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    fn unary(operator: UnOp, direction: UnDirection, expression: Expression) -> Expression {
        Expression::Unary {
            operator,
            direction,
            expression: Box::new(expression),
        }
    }

    fn var(var: &str) -> Expression {
        Expression::Var(var.into())
    }

    fn constant(constant: i64) -> Expression {
        Expression::Constant(constant)
    }

    fn get_ast(input: &str) -> Result<Node, String> {
        let tokens = Lexer::new(&format!("int main(void) {{ {input}; }}")).lex()?;
        let ast = Parser::new(&tokens).parse().expect("parsing failed");
        return Ok(ast);
    }

    #[test]
    fn test_increment_decrement_operators() -> Result<(), String> {
        let test_cases = vec![
            (
                "++x",
                unary(UnOp::Increment, UnDirection::Prefix, var("x.0")),
            ),
            (
                "x++",
                unary(UnOp::Increment, UnDirection::Postfix, var("x.0")),
            ),
            (
                "--x",
                unary(UnOp::Decrement, UnDirection::Prefix, var("x.0")),
            ),
            (
                "x--",
                unary(UnOp::Decrement, UnDirection::Postfix, var("x.0")),
            ),
        ];

        for (code_snippet, expected_expr) in test_cases {
            let ast = get_ast(&format!("int x = 0; {code_snippet}; return x"))?;

            let expected = expected(vec![
                BlockItem::Declaration(Declaration {
                    name: "x.0".to_string(),
                    init: Some(Expression::Constant(0)),
                }),
                BlockItem::Statement(Statement::Expression(expected_expr)),
                BlockItem::Statement(Statement::Return(Expression::Var("x.0".into()))),
            ]);

            assert_eq!(ast, expected);
        }

        Ok(())
    }

    #[test]
    fn test_compound_operators() -> Result<(), String> {
        let test_cases = vec![
            ("x += 1;", binary(BinOp::AddAssign, var("x.0"), constant(1))),
            (
                "x -= 1;",
                binary(BinOp::SubtractAssign, var("x.0"), constant(1)),
            ),
            (
                "x *= 1;",
                binary(BinOp::MultiplyAssign, var("x.0"), constant(1)),
            ),
            (
                "x /= 1;",
                binary(BinOp::DivideAssign, var("x.0"), constant(1)),
            ),
            (
                "x %= 1;",
                binary(BinOp::RemainderAssign, var("x.0"), constant(1)),
            ),
            ("x &= 1;", binary(BinOp::AndAssign, var("x.0"), constant(1))),
            ("x |= 1;", binary(BinOp::OrAssign, var("x.0"), constant(1))),
            ("x ^= 1;", binary(BinOp::XorAssign, var("x.0"), constant(1))),
            (
                "x <<= 1;",
                binary(BinOp::LShiftAssign, var("x.0"), constant(1)),
            ),
            (
                "x >>= 1;",
                binary(BinOp::RShiftAssign, var("x.0"), constant(1)),
            ),
        ];

        for (code_snippet, expected_expr) in test_cases {
            let source = format!("int main(void) {{ int x = 0; {} }}", code_snippet);
            let tokens = Lexer::new(&source).lex()?;
            let ast = Parser::new(&tokens)
                .parse()
                .expect(&format!("parsing failed for: {}", code_snippet));

            let expected = expected(vec![
                BlockItem::Declaration(Declaration {
                    name: "x.0".to_string(),
                    init: Some(Expression::Constant(0)),
                }),
                BlockItem::Statement(Statement::Expression(expected_expr)),
                BlockItem::Statement(Statement::Return(var("x.0"))),
            ]);

            assert_eq!(ast, expected);
        }

        Ok(())
    }

    #[test]
    fn test_null_statement() -> Result<(), String> {
        let tokens = Lexer::new(&format!("int main(void) {{ ; }}")).lex()?;
        let ast = Parser::new(&tokens).parse().expect("parsing failed");

        let expected = expected(vec![
            BlockItem::Statement(Statement::Null),
            BlockItem::Statement(Statement::Return(Expression::Constant(0))),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_using_no_return_statement() -> Result<(), String> {
        let tokens = Lexer::new(&format!("int main(void) {{ int a = 4; a = 0; }}")).lex()?;
        let ast = Parser::new(&tokens).parse().expect("parsing failed");

        let expected = expected(vec![
            BlockItem::Declaration(Declaration {
                name: "a.0".into(),
                init: Some(Expression::Constant(4)),
            }),
            BlockItem::Statement(Statement::Expression(Expression::Assignment {
                left: Box::new(Expression::Var("a.0".into())),
                right: Box::new(Expression::Constant(0)),
            })),
            BlockItem::Statement(Statement::Return(Expression::Var("a.0".into()))),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_using_variable_in_own_initializer() -> Result<(), String> {
        let ast = get_ast("int a = a + 1; return a")?;

        let expected = expected(vec![
            BlockItem::Declaration(Declaration {
                name: "a.0".into(),
                init: Some(binary(
                    BinOp::Add,
                    Expression::Var("a.0".into()),
                    Expression::Constant(1),
                )),
            }),
            BlockItem::Statement(Statement::Return(Expression::Var("a.0".into()))),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_assign_value_to_constant_err() -> Result<(), String> {
        let tokens = Lexer::new("int main(void) { int a; 2 = a * 3; return a; }").lex()?;
        let ast = Parser::new(&tokens).parse();

        assert!(ast.is_err());

        assert_eq!(ast.unwrap_err(), "unknown token in statement: 2");

        Ok(())
    }

    #[test]
    fn test_duplicate_declaration() -> Result<(), String> {
        let tokens = Lexer::new("int main(void) { int a = 3; int a; return a; }").lex()?;
        let ast = Parser::new(&tokens).parse();

        assert!(ast.is_err());

        assert_eq!(ast.unwrap_err(), "a has already been declared");

        Ok(())
    }

    #[test]
    fn test_undeclared_variable() -> Result<(), String> {
        let tokens = Lexer::new("int main(void) { a = 4; return a; }").lex()?;
        let ast = Parser::new(&tokens).parse();

        assert!(ast.is_err());

        assert_eq!(
            ast.unwrap_err(),
            "resolver expected a to be a known variable while resolving expression"
        );

        Ok(())
    }

    #[test]
    fn test_multiple_declarations() -> Result<(), String> {
        let ast = get_ast("int a; int b = 10; a = 25; int c = 5 + 3; return a - (b + c)")?;

        let expected = expected(vec![
            BlockItem::Declaration(Declaration {
                name: "a.0".into(),
                init: None,
            }),
            BlockItem::Declaration(Declaration {
                name: "b.0".into(),
                init: Some(Expression::Constant(10)),
            }),
            BlockItem::Statement(Statement::Expression(Expression::Assignment {
                left: Box::new(Expression::Var("a.0".into())),
                right: Box::new(Expression::Constant(25)),
            })),
            BlockItem::Declaration(Declaration {
                name: "c.0".into(),
                init: Some(binary(
                    BinOp::Add,
                    Expression::Constant(5),
                    Expression::Constant(3),
                )),
            }),
            BlockItem::Statement(Statement::Return(binary(
                BinOp::Subtract,
                Expression::Var("a.0".into()),
                binary(
                    BinOp::Add,
                    Expression::Var("b.0".into()),
                    Expression::Var("c.0".into()),
                ),
            ))),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_uninitialized_declaration() -> Result<(), String> {
        let ast = get_ast("int a; a = 1; return a")?;

        let expected = expected(vec![
            BlockItem::Declaration(Declaration {
                name: "a.0".into(),
                init: None,
            }),
            BlockItem::Statement(Statement::Expression(Expression::Assignment {
                left: Box::new(Expression::Var("a.0".into())),
                right: Box::new(Expression::Constant(1)),
            })),
            BlockItem::Statement(Statement::Return(Expression::Var("a.0".into()))),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_basic_declaration() -> Result<(), String> {
        let ast = get_ast("int a = 1; return a")?;

        let expected = expected(vec![
            BlockItem::Declaration(Declaration {
                name: "a.0".into(),
                init: Some(Expression::Constant(1)),
            }),
            BlockItem::Statement(Statement::Return(Expression::Var("a.0".into()))),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_nested_binary() -> Result<(), String> {
        let ast = get_ast("return (6 + 4) * 3 - (5 + 1)")?;

        let expected = expected(vec![BlockItem::Statement(Statement::Return(binary(
            BinOp::Subtract,
            binary(
                BinOp::Multiply,
                binary(BinOp::Add, Expression::Constant(6), Expression::Constant(4)),
                Expression::Constant(3),
            ),
            binary(BinOp::Add, Expression::Constant(5), Expression::Constant(1)),
        )))]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_bitwise_or() -> Result<(), String> {
        let ast = get_ast("return 3 | 5")?;

        let expected = expected(vec![BlockItem::Statement(Statement::Return(binary(
            BinOp::Or,
            Expression::Constant(3),
            Expression::Constant(5),
        )))]);

        assert_eq!(ast, expected);
        Ok(())
    }

    #[test]
    fn test_bitwise_precedence() -> Result<(), String> {
        let ast = get_ast("return 3 ^ 5 & 12 << 100")?;

        let expected = expected(vec![BlockItem::Statement(Statement::Return(binary(
            BinOp::Xor,
            Expression::Constant(3),
            binary(
                BinOp::And,
                Expression::Constant(5),
                binary(
                    BinOp::LShift,
                    Expression::Constant(12),
                    Expression::Constant(100),
                ),
            ),
        )))]);

        assert_eq!(ast, expected);
        Ok(())
    }

    #[test]
    fn test_bitwise_arithmetic_precedence() -> Result<(), String> {
        let ast = get_ast("return 3 + (~5 | 12) << 100")?;

        let expected = expected(vec![BlockItem::Statement(Statement::Return(binary(
            BinOp::LShift,
            binary(
                BinOp::Add,
                Expression::Constant(3),
                binary(
                    BinOp::Or,
                    Expression::Unary {
                        operator: UnOp::Complement,
                        direction: UnDirection::Prefix,
                        expression: Box::new(Expression::Constant(5)),
                    },
                    Expression::Constant(12),
                ),
            ),
            Expression::Constant(100),
        )))]);

        assert_eq!(ast, expected);
        Ok(())
    }

    #[test]
    fn test_logical_precedence() -> Result<(), String> {
        let ast = get_ast("return 3 && 5 < 12 <= 100 || 7 >= 124")?;

        let expected = expected(vec![BlockItem::Statement(Statement::Return(binary(
            BinOp::DoublePipe,
            binary(
                BinOp::DoubleAmpersand,
                Expression::Constant(3),
                binary(
                    BinOp::LessThanOrEqual,
                    binary(
                        BinOp::LessThan,
                        Expression::Constant(5),
                        Expression::Constant(12),
                    ),
                    Expression::Constant(100),
                ),
            ),
            binary(
                BinOp::GreaterThanOrEqual,
                Expression::Constant(7),
                Expression::Constant(124),
            ),
        )))]);

        assert_eq!(ast, expected);
        Ok(())
    }
}
