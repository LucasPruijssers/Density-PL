// Parser implementation of the DSL
// Parses a stream of tokens into an AST

use std::fmt;
use std::fmt::Display;
use crate::spmt::model::{SPMT, DensityFunction, Function, DensityFunctionRef, FunctionRef};
use crate::compiler::lexer::*;
use crate::compiler::grammar::*;
#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub children: Vec<AST>,
}
impl Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        Ok(write!(f, "{}", self.name)?)
    }
}

#[derive(Clone, Debug)]
pub enum AST {
    Node(Node),
    Leaf(Token),
}
impl Display for AST {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AST::Node(node) => {
                writeln!(f, "Node: {}", node.name)?;

                for (i, child) in node.children.iter().enumerate() {
                    let last = i == node.children.len() - 1;
                    child.fmt_tree(f, "", last)?;
                }

                Ok(())
            }

            AST::Leaf(token) => write!(f, "Leaf: {}", token),
        }
    }
}
impl AST {
    pub fn count_nodes(&self) -> usize {
        match self {
            AST::Node(node) => {
                let mut sum = 0;
                for child in &node.children {
                    sum += child.count_nodes();
                }
                sum
            }
            AST::Leaf(_) => 1
        }
    }
    fn fmt_tree(
        &self,
        f: &mut fmt::Formatter<'_>,
        prefix: &str,
        is_last: bool,
    ) -> fmt::Result {
        let branch = if is_last { "└── " } else { "├── " };

        match self {
            AST::Node(node) => {
                writeln!(f, "{}{}Node: {}", prefix, branch, node.name)?;

                let next_prefix = if is_last {
                    format!("{}    ", prefix)
                } else {
                    format!("{}│   ", prefix)
                };

                for (i, child) in node.children.iter().enumerate() {
                    let last = i == node.children.len() - 1;
                    child.fmt_tree(f, &next_prefix, last)?;
                }
            }
            AST::Leaf(token) => {
                writeln!(f, "{}{}Leaf: {}", prefix, branch, token)?;
            }
        }
        Ok(())
    }
}
impl Production {
    /// Parses a Symbol Vector
    pub fn parse(&self, input: &Vec<Token>, offset: usize, grammar: &Grammar, name: String) -> ParseResult {
        for branch in self.branches.clone() {
            if let Some((ast, local_offset)) = branch.parse(input, offset, grammar, name.clone()) {
                return Ok((ast, local_offset));
            }
        }
        Err(ParseError {
            message: String::from(""),
            token: None,
            production: Some(self),
        })
    }
}
impl Branch {
    /// Parses a Token vector to see if it follows the Branch structure.
    pub fn parse(&self, input: &Vec<Token>, offset: usize, grammar: &Grammar, name: String) -> Option<(AST, usize)> {
        let mut children: Vec<AST> = Vec::new();
        let mut local_offset = offset;
        for symbol in self.symbols.clone() {
            match symbol {
                Symbol::Token(token) => {
                    match token.kind {
                        TokenKind::Empty => {
                            break;
                        }
                        _ => {}
                    }
                    // This can happen at end of file
                    // Just ignore by returning None
                    if (local_offset == input.len()) {
                        return None;
                    }

                    if token == input[local_offset] {
                        let leaf = AST::Leaf(input[local_offset].clone());
                        children.push(leaf);
                        local_offset += 1;
                        continue;
                    } else {
                        return None;
                    }
                }
                Symbol::Production(production) => {
                    if let Some(production_rule) = grammar.productions.get(&production) {
                        if let Ok((ast, offset)) = production_rule.parse(input, local_offset, grammar, production) {
                            local_offset = offset;
                            children.push(ast);
                            continue;
                        } else {
                            return None;
                        }
                    } else {
                        panic!("Production {} not found in the grammar.", production);
                    }
                }
            }
        }
        Some(
            (AST::Node(Node { name, children })
             , local_offset))
    }
}
pub type ParseResult<'a> = Result<(AST, usize), ParseError<'a>>;
#[derive(Debug)]
pub struct ParseError<'a> {
    pub message: String,
    pub token: Option<Token>,
    pub production: Option<&'a Production>,
}

impl Display for ParseError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "[PARSE ERROR] {}", self.message)?;

        match (&self.token, &self.production) {
            (Some(token), Some(production)) => {
                writeln!(f, "Token: {:?}", token)?;
                writeln!(f, "Production: {:?}", production)?;
            }

            (Some(token), None) => {
                writeln!(f, "Token: {}", token)?;
            }

            (None, Some(production)) => {
                writeln!(f, "Production: {}", production)?;
            }

            (None, None) => {}
        }

        Ok(())
    }
}
/// Parses a program into an AST
pub fn parse_program(program: Vec<Token>) -> AST {
    let grammar = grammar();
    let program_production: &Production = grammar.productions.get("PROGRAM").unwrap();
    let parse_result: ParseResult<'_> = program_production.parse(&program, 0, &grammar, "PROGRAM".parse().unwrap());
    match parse_result {
        Ok((ast, offset)) => {
            if offset != program.len() {
                let e = ParseError {
                    message: format!(
                        "Parser stopped preemptively.\nExpected index: {}\nActual index: {}",
                        program.len(),
                        offset
                    ),
                    token: Some(program[offset].clone()),
                    production: None,
                };
                panic!("{}", e)
            } else {
                ast
            }
        }
        Err(e) => {
            panic!("{}", e)
        }
    }
}
