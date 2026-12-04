use std::{iter::Peekable, str::Chars};

use crate::lexer::tokens::*;

pub struct Lexer<'a> {
    pub chars: Peekable<Chars<'a>>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            chars: input.trim().chars().peekable(),
        }
    }

    pub fn lex(&mut self) -> Result<Vec<Token>, String> {
        let mut result = Vec::new();
        while let Some(c) = self.take() {
            match c {
                ' ' | '\t' | '\n' | '\r' => continue,
                '(' => result.push(Token::OpenParen),
                ')' => result.push(Token::CloseParen),
                '{' => result.push(Token::OpenBrace),
                '}' => result.push(Token::CloseBrace),
                ';' => result.push(Token::SemiColon),
                '~' => result.push(Token::Tilde),
                '+' => match self.peek().expect("unexpected eof after +") {
                    '=' => {
                        result.push(Token::PlusEqual);
                        self.take();
                    }
                    '+' => {
                        result.push(Token::DoublePlus);
                        self.take();
                    }
                    _ => result.push(Token::Plus),
                },
                '*' => match self.peek().expect("unexpected eof after *") {
                    '=' => {
                        result.push(Token::StarEqual);
                        self.take();
                    }
                    _ => result.push(Token::Star),
                },
                '%' => match self.peek().expect("unexpected eof after %") {
                    '=' => {
                        result.push(Token::ModuloEqual);
                        self.take();
                    }
                    _ => result.push(Token::Modulo),
                },
                '=' => match self.peek().expect("unexpected eof after =") {
                    '=' => {
                        result.push(Token::DoubleEqual);
                        self.take();
                    }
                    _ => result.push(Token::Equal),
                },
                '&' => match self.peek().expect("unexpected eof after &") {
                    '&' => {
                        result.push(Token::DoubleAmpersand);
                        self.take();
                    }
                    '=' => {
                        result.push(Token::AmpersandEqual);
                        self.take();
                    }
                    _ => result.push(Token::Ampersand),
                },
                '|' => match self.peek().expect("unexpected eof after |") {
                    '|' => {
                        result.push(Token::DoublePipe);
                        self.take();
                    }
                    '=' => {
                        result.push(Token::PipeEqual);
                        self.take();
                    }
                    _ => result.push(Token::Pipe),
                },
                '^' => match self.peek().expect("unexpected eof after ^") {
                    '=' => {
                        result.push(Token::CarrotEqual);
                        self.take();
                    }
                    _ => result.push(Token::Carrot),
                },
                '!' => match self.peek().expect("unexpected eof after !") {
                    '=' => {
                        result.push(Token::BangEqual);
                        self.take();
                    }
                    _ => result.push(Token::Bang),
                },
                '>' => match self.peek().expect("unexpected eof after >") {
                    '>' => {
                        self.take();
                        match self.peek().expect("unexpected eof after >>") {
                            '=' => {
                                result.push(Token::RShiftEqual);
                                self.take();
                            }
                            _ => {
                                result.push(Token::RShift);
                                self.take();
                            }
                        }
                    }
                    '=' => {
                        result.push(Token::GreaterThanOrEqual);
                        self.take();
                    }
                    _ => {
                        result.push(Token::GreaterThan);
                        self.take();
                    }
                },
                '<' => match self.peek().expect("unexpected eof after <") {
                    '<' => {
                        self.take();
                        match self.peek().expect("unexpected eof after <<") {
                            '=' => {
                                result.push(Token::LShiftEqual);
                                self.take();
                            }
                            _ => {
                                result.push(Token::LShift);
                                self.take();
                            }
                        }
                    }
                    '=' => {
                        result.push(Token::LessThanOrEqual);
                        self.take();
                    }
                    _ => {
                        result.push(Token::LessThan);
                        self.take();
                    }
                },
                '-' => match self.peek().expect("unexpected eof after -") {
                    '-' => {
                        result.push(Token::DoubleHyphen);
                        self.take();
                    }
                    '=' => {
                        result.push(Token::MinusEqual);
                        self.take();
                    }
                    _ => result.push(Token::Hyphen),
                },
                '/' => match self.peek().expect("unexpected eof after /") {
                    '/' => {
                        self.skip_comment();
                    }
                    '=' => {
                        result.push(Token::ForwardSlashEqual);
                        self.take();
                    }
                    _ => result.push(Token::ForwardSlash),
                },
                _ => {
                    if c.is_alphabetic() {
                        result.push(self.identifier(c));
                    } else if c.is_numeric() {
                        result.push(self.constant(c));
                    } else {
                        return Err(format!("Invalid character {c}"));
                    }
                }
            }
        }

        Ok(result)
    }

    fn peek(&mut self) -> Option<&char> {
        self.chars.peek()
    }

    fn take(&mut self) -> Option<char> {
        self.chars.next()
    }

    fn skip_comment(&mut self) {
        while let Some(c) = self.take() {
            if c == '\n' {
                break;
            }
        }
    }

    fn constant<'b>(&mut self, c: char) -> Token {
        let mut buffer = String::from(c);
        while let Some(ch) = self.peek() {
            if ch.is_numeric() {
                buffer.push(*ch);
                self.take();
                continue;
            }
            break;
        }
        let constant = buffer
            .parse::<i64>()
            .expect("constant is not parseable to i64");
        Token::Constant(constant)
    }

    fn identifier<'b>(&mut self, c: char) -> Token {
        let mut buffer = String::from(c);
        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() {
                buffer.push(*ch);
                self.take();
                continue;
            }
            break;
        }
        match buffer.as_str() {
            "int" => Token::Int,
            "void" => Token::Void,
            "return" => Token::Return,
            _ => Token::Identifier(buffer),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(variance: &str) -> String {
        format!("int main(void) {{ return {variance};}}")
    }

    fn expected(tokens: Vec<Token>) -> Vec<Token> {
        let mut result = vec![
            Token::Int,
            Token::Identifier("main".into()),
            Token::OpenParen,
            Token::Void,
            Token::CloseParen,
            Token::OpenBrace,
            Token::Return,
        ];
        result.extend(tokens);
        result.extend(vec![Token::SemiColon, Token::CloseBrace]);
        return result;
    }

    #[test]
    fn test_compound_assignment() {
        let tokens = Lexer::new(&input("+= -= *= /= %= &= |= ^= <<= >>="))
            .lex()
            .expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::PlusEqual,
                Token::MinusEqual,
                Token::StarEqual,
                Token::ForwardSlashEqual,
                Token::ModuloEqual,
                Token::AmpersandEqual,
                Token::PipeEqual,
                Token::CarrotEqual,
                Token::LShiftEqual,
                Token::RShiftEqual,
            ])
        );
    }

    #[test]
    fn test_full_function() {
        let tokens = Lexer::new(&input("100")).lex().expect("lexing failed");

        assert_eq!(tokens, expected(vec![Token::Constant(100)]));
    }

    #[test]
    fn test_negate() {
        let tokens = Lexer::new(&input("-100")).lex().expect("lexing failed");

        assert_eq!(tokens, expected(vec![Token::Hyphen, Token::Constant(100)]));
    }

    #[test]
    fn test_complement() {
        let tokens = Lexer::new(&input("~100")).lex().expect("lexing failed");

        assert_eq!(tokens, expected(vec![Token::Tilde, Token::Constant(100)]));
    }

    #[test]
    fn test_simple_binary() {
        let tokens = Lexer::new(&input("100 + 300"))
            .lex()
            .expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::Constant(100),
                Token::Plus,
                Token::Constant(300)
            ])
        );
    }

    #[test]
    fn test_grouped() {
        let tokens = Lexer::new(&input("(6 + 4) * 3 - (5 + 1)"))
            .lex()
            .expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::OpenParen,
                Token::Constant(6),
                Token::Plus,
                Token::Constant(4),
                Token::CloseParen,
                Token::Star,
                Token::Constant(3),
                Token::Hyphen,
                Token::OpenParen,
                Token::Constant(5),
                Token::Plus,
                Token::Constant(1),
                Token::CloseParen,
            ])
        );
    }

    #[test]
    fn test_and() {
        let tokens = Lexer::new(&input("3 & 5")).lex().expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::Constant(3),
                Token::Ampersand,
                Token::Constant(5)
            ])
        )
    }

    #[test]
    fn test_or() {
        let tokens = Lexer::new(&input("1 | 2")).lex().expect("lexing failed");
        assert_eq!(
            tokens,
            expected(vec![Token::Constant(1), Token::Pipe, Token::Constant(2)])
        )
    }

    #[test]
    fn test_xor() {
        let tokens = Lexer::new(&input("7 ^ 1")).lex().expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![Token::Constant(7), Token::Carrot, Token::Constant(1)])
        )
    }

    #[test]
    fn test_left_shift() {
        let tokens = Lexer::new(&input("35 << 2")).lex().expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![Token::Constant(35), Token::LShift, Token::Constant(2)])
        )
    }

    #[test]
    fn test_right_shift() {
        let tokens = Lexer::new(&input("1000 >> 4"))
            .lex()
            .expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::Constant(1000),
                Token::RShift,
                Token::Constant(4)
            ])
        )
    }

    #[test]
    fn test_right_shift_negative() {
        let tokens = Lexer::new(&input("-5 >> 30")).lex().expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::Hyphen,
                Token::Constant(5),
                Token::RShift,
                Token::Constant(30)
            ])
        )
    }

    #[test]
    fn test_precedence() {
        let tokens = Lexer::new(&input("40 << 4 + 12 >> 1"))
            .lex()
            .expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::Constant(40),
                Token::LShift,
                Token::Constant(4),
                Token::Plus,
                Token::Constant(12),
                Token::RShift,
                Token::Constant(1)
            ])
        )
    }

    #[test]
    fn test_bangs() {
        let tokens = Lexer::new(&input("!5 ! 30")).lex().expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::Bang,
                Token::Constant(5),
                Token::Bang,
                Token::Constant(30)
            ])
        )
    }

    #[test]
    fn test_double_tokens() {
        let tokens = Lexer::new(&input("!!=5 != 30 && || =="))
            .lex()
            .expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::Bang,
                Token::BangEqual,
                Token::Constant(5),
                Token::BangEqual,
                Token::Constant(30),
                Token::DoubleAmpersand,
                Token::DoublePipe,
                Token::DoubleEqual,
            ])
        )
    }

    #[test]
    fn test_lt_lte_gt_gte() {
        let tokens = Lexer::new(&input("3 < 4 <= 4 > 3 >= 3"))
            .lex()
            .expect("lexing failed");

        assert_eq!(
            tokens,
            expected(vec![
                Token::Constant(3),
                Token::LessThan,
                Token::Constant(4),
                Token::LessThanOrEqual,
                Token::Constant(4),
                Token::GreaterThan,
                Token::Constant(3),
                Token::GreaterThanOrEqual,
                Token::Constant(3),
            ])
        )
    }
}
