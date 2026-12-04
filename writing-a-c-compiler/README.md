# Writing A C Compiler

Rust implementation for Nora Sandlers 'Writing A C Compiler' book.

## ASDL

The ASDL is a programming language agnostic way to describe an AST that will be made by a parser. All terms on the left of the `=` represent an AST node, while everything on the right represents what the node is made out of.

```
program = Program(function)
function = Function(identifier name, block_item* body)
block_item = S(statement) | D(declaration)
declaration = Declaration(identifier name, exp? init)
statement = Return(exp) | Expression(exp) | Null
exp = Constant(int) 
    | Var(identifier)
    | Unary(unary_operator, exp)
    | Binary(binary_operator, exp, exp)
    | Assignment(exp, exp)
unary_operator = Complement | Negate
binary_operator = Add | Subtract | Multiply | Divide | Remainder | And | Or | Equal | NotEqual | LessThan | LessOrEqual | GreaterThan | GreaterOrEqual
```

## Formal Grammar
The formal grammar describes a more strict ruleset for the grammar of a particular programming language. It follows the ASDL somewhat closely, but has more details. For example, the ASDL leaves out that a function needs to have an opening and closing brace.

```
<program> ::= <function>
<function> ::= "int" <identifier> "(" "void" ")" "{" { <block-item> } "}"
<block-item> ::= <statement> | <declaration>
<declaration> ::= "int" <identifier> [ "=" <exp> ] ";"
<statement> ::= "return" <exp> ";" | <exp> ";" | ";"
<exp> ::= <factor> | <exp> <binop> <exp>
<factor> ::= <int> | <identifier> | <unop> <factor> | "(" <exp> ")"
<unop> ::= "-" | "~" | "!"
<binop> ::= "-" | "+" | "*" | "/" | "%" | "&&" | "||" | "==" | "!=" | "<" | "<=" | ">" | ">=" | "="
<identifier> ::= ? An identifier token ?
<int> ::= ? A constant token ?
```

## Tacky ASDL

```
program = Program(function)
function = Function(identifier, 1 instruction* body)
instruction = Return(val) 
              | Unary(unop, val src, val dst)
              | Binary(binop, val src1, val src2, val dst)
              | Copy(val src, val dst)
              | Jump(identifier target)
              | JumpIfZero(val condition, identifier target)
              | JumpIfNotZero(val condition, identifier target)
              | Label(identifier)
val = Constant(int) | Var(identifier)
unop = Complement | Negate | Not
binop = Add | Subtract | Multiply | Divide | Remainder | Equal | NotEqual | LessThan | LessOrEqual | GreaterThan | GreaterOrEqual
```

## Assembly ASDL

```
program = Program(function)
function = Function(identifier name, instruction* instructions)
instruction = Mov(operand src, operand dst) 
            | Unary(unop, operand)
            | Binary(binop, operand, operand)
            | Idiv(operand)
            | Cdq
            | AllocateStack(int)
            | Ret
unop = Neg | Not
binop = Add | Sub | Mult
operand = Imm(int) | Reg(reg) | Pseudo(identifier) | Stack(int)
reg = AX | DX | R10 | R11
```

## Dependencies
Some noteworthy dependencies specifically for the testing:

Rust (`cargo llvm-cov nextest`):
- [cargo-nextest](https://nexte.st/)
- [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)

It's recommended to install these for faster test execution and line coverage using `cargo llvm-cov nextest`

Python (`uv run pytest -n 4`):
- [pytest](https://docs.pytest.org/en/stable/)
- [pytest-xdist](https://pytest-xdist.readthedocs.io/en/latest/)