use crate::{
    parser::{BlockItem, Expression, Node, Statement},
    tacky::{TackyBinOp, TackyInstruction, TackyNode, TackyUnOp, TackyValue},
};

pub struct TackyParser<'a> {
    pub ast: &'a Node,
    pub temp_count: u32,
    pub temp_false_count: u32,
    pub temp_true_count: u32,
    pub temp_end_count: u32,
}

impl<'a> TackyParser<'a> {
    pub fn new(ast: &'a Node) -> Self {
        Self {
            ast,
            temp_count: 0,
            temp_false_count: 0,
            temp_true_count: 0,
            temp_end_count: 0,
        }
    }

    pub fn parse(&mut self) -> Result<TackyNode, String> {
        match self.ast {
            Node::Function { name, body } => Ok(TackyNode::Function {
                name: name.to_string(),
                instructions: self.to_tacky_instructions(body)?,
            }),
        }
    }

    fn to_tacky_instructions(
        &mut self,
        block_items: &Vec<BlockItem>,
    ) -> Result<Vec<TackyInstruction>, String> {
        let mut instructions = vec![];

        for block_item in block_items.iter() {
            match block_item {
                BlockItem::Statement(statement) => match statement {
                    Statement::Return(expression) => {
                        let value = self.emit_expression(expression, &mut instructions)?;
                        instructions.push(TackyInstruction::Return(value));
                    }
                    Statement::Expression(expression) => {
                        self.emit_expression(expression, &mut instructions)?;
                    }
                    _ => todo!(),
                },
                BlockItem::Declaration(declaration) => {
                    if let Some(init) = &declaration.init {
                        let value = self.emit_expression(init, &mut instructions)?;

                        instructions.push(TackyInstruction::Copy {
                            src: value,
                            dst: TackyValue::Var(declaration.name.clone()),
                        });
                    }
                }
            }
        }

        Ok(instructions)
    }

    fn emit_expression(
        &mut self,
        expression: &Expression,
        instructions: &mut Vec<TackyInstruction>,
    ) -> Result<TackyValue, String> {
        match expression {
            Expression::Constant(value) => Ok(TackyValue::Constant(*value)),
            Expression::Unary {
                operator,
                expression,
                ..
            } => {
                let inner_value = self.emit_expression(&expression, instructions)?;
                let dst = {
                    let tmp = format!("tmp.{}", self.temp_count);
                    self.temp_count += 1;
                    TackyValue::Var(tmp)
                };

                instructions.push(TackyInstruction::Unary {
                    operator: TackyUnOp::from(operator),
                    src: inner_value,
                    dst: dst.clone(),
                });
                Ok(dst)
            }
            Expression::Binary {
                operator,
                left,
                right,
            } => {
                let operator = TackyBinOp::from(operator);

                match operator {
                    TackyBinOp::DoubleAmpersand => {
                        let dst = {
                            let tmp = format!("tmp.{}", self.temp_count);
                            self.temp_count += 1;
                            TackyValue::Var(tmp)
                        };

                        let false_label = format!("tmp_false.{}", self.temp_false_count);
                        self.temp_false_count += 1;

                        let end_label = format!("tmp_end.{}", self.temp_end_count);
                        self.temp_end_count += 1;

                        let left = self.emit_expression(&left, instructions)?;
                        instructions.push(TackyInstruction::JumpIfZero {
                            condition: left,
                            target: false_label.clone(),
                        });

                        let right = self.emit_expression(&right, instructions)?;
                        instructions.push(TackyInstruction::JumpIfZero {
                            condition: right,
                            target: false_label.clone(),
                        });

                        instructions.push(TackyInstruction::Copy {
                            src: TackyValue::Constant(1),
                            dst: dst.clone(),
                        });

                        instructions.push(TackyInstruction::Jump {
                            target: end_label.clone(),
                        });

                        instructions.push(TackyInstruction::Label(false_label.clone()));

                        instructions.push(TackyInstruction::Copy {
                            src: TackyValue::Constant(0),
                            dst: dst.clone(),
                        });

                        instructions.push(TackyInstruction::Label(end_label.clone()));
                        Ok(dst)
                    }
                    TackyBinOp::DoublePipe => {
                        let dst = {
                            let tmp = format!("tmp.{}", self.temp_count);
                            self.temp_count += 1;
                            TackyValue::Var(tmp)
                        };

                        let true_label = format!("tmp_true.{}", self.temp_true_count);
                        self.temp_true_count += 1;

                        let end_label = format!("tmp_end.{}", self.temp_end_count);
                        self.temp_end_count += 1;

                        let left = self.emit_expression(&left, instructions)?;
                        instructions.push(TackyInstruction::JumpIfNotZero {
                            condition: left,
                            target: true_label.clone(),
                        });

                        let right = self.emit_expression(&right, instructions)?;
                        instructions.push(TackyInstruction::JumpIfNotZero {
                            condition: right,
                            target: true_label.clone(),
                        });

                        instructions.push(TackyInstruction::Copy {
                            src: TackyValue::Constant(0),
                            dst: dst.clone(),
                        });

                        instructions.push(TackyInstruction::Jump {
                            target: end_label.clone(),
                        });

                        instructions.push(TackyInstruction::Label(true_label.clone()));

                        instructions.push(TackyInstruction::Copy {
                            src: TackyValue::Constant(1),
                            dst: dst.clone(),
                        });

                        instructions.push(TackyInstruction::Label(end_label.clone()));
                        Ok(dst)
                    }
                    _ => {
                        let src_left = self.emit_expression(&left, instructions)?;
                        let src_right = self.emit_expression(&right, instructions)?;
                        let dst = {
                            let tmp = format!("tmp.{}", self.temp_count);
                            self.temp_count += 1;
                            TackyValue::Var(tmp)
                        };

                        instructions.push(TackyInstruction::Binary {
                            operator,
                            src1: src_left,
                            src2: src_right,
                            dst: dst.clone(),
                        });
                        Ok(dst)
                    }
                }
            }
            Expression::Var(variable) => Ok(TackyValue::Var(variable.into())),
            Expression::Assignment { left, right } => {
                let lhs = self.emit_expression(*&left, instructions)?;
                let rhs = self.emit_expression(*&right, instructions)?;

                instructions.push(TackyInstruction::Copy {
                    src: rhs,
                    dst: lhs.clone(),
                });

                return Ok(lhs);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lexer::Lexer, parser::Parser};

    fn get_ast(input: &str) -> Result<TackyNode, String> {
        let tokens = Lexer::new(&format!("int main(void) {{ {input}; }}")).lex()?;
        let ast = Parser::new(&tokens).parse().expect("parsing failed");
        let tacky_ast = TackyParser::new(&ast)
            .parse()
            .expect("tacky parsing failed");

        return Ok(tacky_ast);
    }

    fn expected(instructions: Vec<TackyInstruction>) -> TackyNode {
        TackyNode::Function {
            name: "main".into(),
            instructions,
        }
    }

    fn copy(src: TackyValue, dst: TackyValue) -> TackyInstruction {
        TackyInstruction::Copy { src, dst }
    }

    fn constant(value: i64) -> TackyValue {
        TackyValue::Constant(value)
    }

    fn var(value: &str) -> TackyValue {
        TackyValue::Var(value.into())
    }

    fn binary(
        operator: TackyBinOp,
        src1: TackyValue,
        src2: TackyValue,
        dst: TackyValue,
    ) -> TackyInstruction {
        TackyInstruction::Binary {
            operator,
            src1,
            src2,
            dst,
        }
    }

    fn unary(operator: TackyUnOp, src: TackyValue, dst: TackyValue) -> TackyInstruction {
        TackyInstruction::Unary { operator, src, dst }
    }

    #[test]
    fn test_using_variable_in_own_initializer() -> Result<(), String> {
        let ast = get_ast("int a = a + 1; return a")?;

        let expected = expected(vec![
            binary(TackyBinOp::Add, var("a.0"), constant(1), var("tmp.0")),
            copy(var("tmp.0"), var("a.0")),
            TackyInstruction::Return(var("a.0")),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_multiple_declarations() -> Result<(), String> {
        let ast = get_ast("int a; int b = 10; a = 25; int c = 5 + 3; return a - (b + c)")?;

        let expected = expected(vec![
            copy(constant(10), var("b.0")),
            copy(constant(25), var("a.0")),
            binary(TackyBinOp::Add, constant(5), constant(3), var("tmp.0")),
            copy(var("tmp.0"), var("c.0")),
            binary(TackyBinOp::Add, var("b.0"), var("c.0"), var("tmp.1")),
            binary(TackyBinOp::Subtract, var("a.0"), var("tmp.1"), var("tmp.2")),
            TackyInstruction::Return(var("tmp.2")),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_basic_declaration() -> Result<(), String> {
        let ast = get_ast("int a = 1; return a")?;

        let expected = expected(vec![
            copy(constant(1), var("a.0")),
            TackyInstruction::Return(var("a.0")),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_uninitialized_declaration() -> Result<(), String> {
        let ast = get_ast("int a; a = 1; return a")?;

        let expected = expected(vec![
            copy(constant(1), var("a.0")),
            TackyInstruction::Return(var("a.0")),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_less_than_or_equal() -> Result<(), String> {
        let ast = get_ast("return 3 <= 5")?;

        let expected = expected(vec![
            binary(
                TackyBinOp::LessThanOrEqual,
                constant(3),
                constant(5),
                var("tmp.0"),
            ),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_not() -> Result<(), String> {
        let ast = get_ast("return !3")?;

        let expected = expected(vec![
            unary(TackyUnOp::Not, constant(3), var("tmp.0")),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_double_ampersand() -> Result<(), String> {
        let ast = get_ast("return 0 && 0")?;

        let expected = expected(vec![
            TackyInstruction::JumpIfZero {
                condition: TackyValue::Constant(0),
                target: "tmp_false.0".to_string(),
            },
            TackyInstruction::JumpIfZero {
                condition: TackyValue::Constant(0),
                target: "tmp_false.0".to_string(),
            },
            copy(constant(1), var("tmp.0")),
            TackyInstruction::Jump {
                target: "tmp_end.0".to_string(),
            },
            TackyInstruction::Label("tmp_false.0".to_string()),
            copy(constant(0), var("tmp.0")),
            TackyInstruction::Label("tmp_end.0".to_string()),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_double_pipe() -> Result<(), String> {
        let ast = get_ast("return 0 || 0")?;

        let expected = expected(vec![
            TackyInstruction::JumpIfNotZero {
                condition: TackyValue::Constant(0),
                target: "tmp_true.0".to_string(),
            },
            TackyInstruction::JumpIfNotZero {
                condition: TackyValue::Constant(0),
                target: "tmp_true.0".to_string(),
            },
            copy(constant(0), var("tmp.0")),
            TackyInstruction::Jump {
                target: "tmp_end.0".to_string(),
            },
            TackyInstruction::Label("tmp_true.0".to_string()),
            copy(constant(1), var("tmp.0")),
            TackyInstruction::Label("tmp_end.0".to_string()),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_equal() -> Result<(), String> {
        let ast = get_ast("return 3 == 5")?;

        let expected = expected(vec![
            binary(TackyBinOp::Equal, constant(3), constant(5), var("tmp.0")),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_bitwise_or() -> Result<(), String> {
        let ast = get_ast("return 3 | 5")?;

        let expected = expected(vec![
            binary(TackyBinOp::Or, constant(3), constant(5), var("tmp.0")),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);
        Ok(())
    }

    #[test]
    fn test_bitwise_xor() -> Result<(), String> {
        let ast = get_ast("return 3 ^ 5")?;

        let expected = expected(vec![
            binary(TackyBinOp::Xor, constant(3), constant(5), var("tmp.0")),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);
        Ok(())
    }

    #[test]
    fn test_bitwise_lshift() -> Result<(), String> {
        let ast = get_ast("return 3 << 5")?;

        let expected = expected(vec![
            binary(TackyBinOp::LShift, constant(3), constant(5), var("tmp.0")),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_bitwise_rshift() -> Result<(), String> {
        let ast = get_ast("return 3 >> 5")?;

        let expected = expected(vec![
            binary(TackyBinOp::RShift, constant(3), constant(5), var("tmp.0")),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }

    #[test]
    fn test_bitwise_and() -> Result<(), String> {
        let ast = get_ast("return 3 & 5")?;

        let expected = expected(vec![
            binary(TackyBinOp::And, constant(3), constant(5), var("tmp.0")),
            TackyInstruction::Return(TackyValue::Var("tmp.0".into())),
        ]);

        assert_eq!(ast, expected);

        Ok(())
    }
}
