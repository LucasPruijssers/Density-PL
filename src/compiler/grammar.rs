use crate::compiler::constants::*;
use crate::compiler::lexer::*;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::vec;


#[derive(Debug, Clone)]
pub enum Symbol {
    Token(Token),
    Production(String),
}


impl Display for Symbol {
    fn fmt(&self, f: &mut Formatter) -> Result<(), std::fmt::Error> {
        match self {
            Symbol::Token(token) => write!(f, "{}", token),
            Symbol::Production(production) => write!(f, "{}", production),
        }
    }
}
/// A branch of a Grammar Production
#[derive(Debug, Clone)]
pub struct Branch {
    pub(crate) symbols: Vec<Symbol>,
}

impl PartialEq<Symbol> for Symbol {
    fn eq(&self, other: &Symbol) -> bool {
        match (self, other) {
            (Symbol::Token(token_self), Symbol::Token(token_other)) => token_self == token_other,
            (Symbol::Production(a), Symbol::Production(b)) => a == b,
            _ => false,
        }
    }
}

impl Branch {
    /// Creates a new branch
    fn new(symbols: Vec<Symbol>) -> Branch {
        Branch { symbols }
    }

    /// Abstracts operator boilerplate
    fn operator(operator: &str) -> Branch {
        Branch::new(vec![Symbol::Token(Token::new(TokenKind::Operator(operator.parse().unwrap()), operator.len()))])
    }
    /// Abstracts literal boilerplate
    fn literal(literal: &str) -> Branch {
        Branch::new(vec![Symbol::Token(Token::new(TokenKind::Literal(literal.parse().unwrap()), literal.len()))])
    }

    /// Abstracts identifier boilerplate
    fn identifier() -> Branch {
        Branch::new(vec![Symbol::Token(Token::new(TokenKind::Identifier(IDENTIFIER.to_string()), IDENTIFIER.len()))])
    }
}

impl Display for Branch {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for (i, symbol) in self.symbols.iter().enumerate() {
            if i > 0 {
                write!(f, " ")?;
            }

            write!(f, "{symbol}")?;
        }

        Ok(())
    }
}

/// A "Rule" in the DSL Grammar.
#[derive(Debug)]
pub struct Production {
    name: String,
    pub(crate) branches: Vec<Branch>,
}
impl Production {
    /// Creates a new Production from a Vector of Branches
    fn new<B: Into<Vec<Branch>>>(name: String, branches: B) -> Production {
        Production {
            name: name.to_uppercase(),
            branches: branches.into(),
        }
    }

    /// Creates a keyword production from a string

    fn keyword(name: &str, keyword: &str) -> Production {
        Production {
            name: String::from(name),
            branches: vec![
                Branch::new(vec![
                    Symbol::Token(Token::keyword(keyword))
                ])
            ],
        }
    }

    /// Creates a punctuation production from a string
    fn punctuation(name: &str, punctuation: &str) -> Production {
        Production {
            name: String::from(name),
            branches: vec![
                Branch::new(vec![
                    Symbol::Token(Token::punctuation(punctuation))
                ])
            ],
        }
    }
}
impl<'a> IntoIterator for &'a Production {
    type Item = &'a Branch;
    type IntoIter = std::slice::Iter<'a, Branch>;

    fn into_iter(self) -> Self::IntoIter {
        self.branches.iter()
    }
}
impl Display for Production {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} -> ", self.name)?;

        for (i, branch) in self.branches.iter().enumerate() {
            if i > 0 {
                write!(f, "\n   | ")?;
            }

            write!(f, "{branch}")?;
        }

        Ok(())
    }
}
#[derive(Debug)]
pub struct Grammar {
    pub productions: HashMap<String, Production>,
}
impl Grammar {
    pub fn new(productions: HashMap<String, Production>) -> Grammar {
        Grammar { productions }
    }
}

impl Display for Grammar {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for (i, (_, production)) in self.productions.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }

            write!(f, "{production}")?;
        }

        Ok(())
    }
}
/// ===========================================================
///                  GRAMMAR DEFINITION
/// ===========================================================

/// Defines program production
fn program(production: &mut HashMap<String, Production>) {
    let branch: Branch = Branch::new(vec![Symbol::Production(STATEMENT_LIST.parse().unwrap())]);
    let prod: Production = Production::new(PROGRAM.parse().unwrap(), vec![branch]);
    production.insert(PROGRAM.to_string(), prod);
}


/// Defines type production
fn types(production: &mut HashMap<String, Production>) {
    // ARRAY
    let l_square: Symbol = Symbol::Token(Token::punctuation(L_SQUARE));
    let types: Symbol = Symbol::Production(TYPE.parse().unwrap());
    let r_square: Symbol = Symbol::Token(Token::punctuation(R_SQUARE));
    let array_type: Production = Production::new(ARRAY.parse().unwrap(), vec![
        Branch::new(vec![l_square, types, r_square]),
    ]);
    production.insert(ARRAY.to_string(), array_type);

    // FLOAT
    let prod: Production = Production::new(FLOAT.parse().unwrap(), vec![
        Branch::new(vec![Symbol::Token(Token::types(FLOAT.parse().unwrap(), 0))])
    ]);
    production.insert(FLOAT.to_string(), prod);

    // INT
    let prod: Production = Production::new(INT.parse().unwrap(), vec![
        Branch::new(vec![Symbol::Token(Token::types(INT.parse().unwrap(), 0))])
    ]);
    production.insert(INT.to_string(), prod);

    // LONG
    let prod: Production = Production::new(LONG.parse().unwrap(), vec![
        Branch::new(vec![Symbol::Token(Token::types(LONG.parse().unwrap(), 0))])
    ]);
    production.insert(LONG.to_string(), prod);

    // VEC
    let prod: Production = Production::new(VEC.to_string(), vec![
        Branch::new(vec![Symbol::Token(Token::types(VEC.parse().unwrap(), 0))])
    ]);
    production.insert(VEC.to_string(), prod);

    // POS
    let prod: Production = Production::new(POS.to_string(), vec![
        Branch::new(vec![Symbol::Token(Token::types(POS.parse().unwrap(), 0))])
    ]);
    production.insert(POS.to_string(), prod);

    let prod: Production = Production::new(PERM.to_string(), vec![
        Branch::new(vec![Symbol::Token(Token::types(PERM.parse().unwrap(), 0))])
    ]);
    production.insert(PERM.to_string(), prod);

    let prod: Production = Production::new(DENSE.to_string(), vec![
        Branch::new(vec![Symbol::Token(Token::types(DENSE.parse().unwrap(), 0))])
    ]);
    production.insert(DENSE.to_string(), prod);
    // PERM
    //DENSE


    // TYPE
    let array: Branch = Branch::new(vec![Symbol::Production(ARRAY.parse().unwrap())]);
    let float: Branch = Branch::new(vec![Symbol::Production(FLOAT.parse().unwrap())]);
    let int: Branch = Branch::new(vec![Symbol::Production(INT.parse().unwrap())]);
    let long: Branch = Branch::new(vec![Symbol::Production(LONG.parse().unwrap())]);
    let pos: Branch = Branch::new(vec![Symbol::Production(POS.parse().unwrap())]);
    let vec: Branch = Branch::new(vec![Symbol::Production(VEC.parse().unwrap())]);
    let perm: Branch = Branch::new(vec![Symbol::Production(PERM.parse().unwrap())]);
    let dense: Branch = Branch::new(vec![Symbol::Production(DENSE.parse().unwrap())]);
    let prod: Production = Production::new(TYPE.parse().unwrap(), vec![
        array,
        float,
        int,
        long,
        pos,
        vec,
        perm,
        dense
    ]);
    production.insert(TYPE.to_string(), prod);
}


fn parameter_list(production: &mut HashMap<String, Production>) {
    let parameter: Symbol = Symbol::Production(PARAMETER.parse().unwrap());
    let comma: Symbol = Symbol::Token(Token::punctuation(COMMA));
    let parameter_list: Symbol = Symbol::Production(PARAMETER_LIST.parse().unwrap());
    let branch_list: Branch = Branch::new(vec![
        parameter, comma, parameter_list
    ]);

    let parameter: Symbol = Symbol::Production(PARAMETER.parse().unwrap());
    let branch: Branch = Branch::new(vec![
        parameter,
    ]);
    let prod: Production = Production::new(PARAMETER_LIST.parse().unwrap(), vec![
        branch_list, branch
    ]);
    production.insert(PARAMETER_LIST.to_string(), prod);
}
/// Defines parameters/argument productions
fn parameter(production: &mut HashMap<String, Production>) {
    let ident: Symbol = Symbol::Token(Token::new(
        TokenKind::Identifier(IDENTIFIER.parse().unwrap()),
        IDENTIFIER.len(),
    ));
    let colon: Symbol = Symbol::Token(Token::punctuation(COLON));
    let types: Symbol = Symbol::Production(TYPE.parse().unwrap());
    let branch0: Branch = Branch::new(vec![
        ident,
        colon,
        types,
    ]);
    let branch1: Branch = Branch::new(vec![
        Symbol::Token(Token::empty())
    ]);
    let prod: Production = Production::new(PARAMETER.parse().unwrap(), vec![
        branch0, branch1
    ]);
    production.insert(PARAMETER.to_string(), prod);
}

/// Defines a list of statements or empty
fn statement_list(production: &mut HashMap<String, Production>) {
    let empty_branch: Branch = Branch::new(vec![
        Symbol::Token(Token::new(TokenKind::Empty, 0))
    ]);
    let statement_branch: Branch = Branch::new(vec![
        Symbol::Production(STATEMENT.parse().unwrap()),
        Symbol::Production(STATEMENT_LIST.parse().unwrap()),
    ]);
    let prod: Production = Production::new(STATEMENT_LIST.parse().unwrap(), vec![
        statement_branch,
        empty_branch
    ]);
    production.insert(STATEMENT_LIST.to_string(), prod);
}

/// Defines list of function arguments
fn argument_list(production: &mut HashMap<String, Production>) {
    let empty_branch = Branch::new(vec![
        Symbol::Token(Token::new(TokenKind::Empty, 0))
    ]);

    let comma_branch = Branch::new(vec![
        Symbol::Production(ARGUMENT.parse().unwrap()),
        Symbol::Token(Token::punctuation(COMMA)),
        Symbol::Production(ARGUMENT_LIST.parse().unwrap())
    ]);

    let single_branch = Branch::new(vec![
        Symbol::Production(ARGUMENT.parse().unwrap())
    ]);

    let prod = Production::new(
        ARGUMENT_LIST.parse().unwrap(),
        vec![
            comma_branch,
            single_branch,
            empty_branch
        ],
    );

    production.insert(ARGUMENT_LIST.to_string(), prod);
}

/// Defines an argument
fn argument(production: &mut HashMap<String, Production>) {
    let expression: Branch = Branch::new(vec![Symbol::Production(EXPRESSION.parse().unwrap())]);
    let identifier: Branch = Branch::identifier();
    let empty: Branch = Branch::new(vec![Symbol::Token(Token::new(TokenKind::Empty, 0))]);
    let prod: Production = Production::new(ARGUMENT.parse().unwrap(), vec![expression, identifier, empty]);
    production.insert(ARGUMENT.to_string(), prod);
}

/// Defines statement production
fn statement(production: &mut HashMap<String, Production>) {
    let import_statement: Branch = Branch::new(vec![Symbol::Production(IMPORT_STATEMENT.parse().unwrap())]);
    let main_statement: Branch = Branch::new(vec![Symbol::Production(MAIN_STATEMENT.parse().unwrap())]);
    let density_statement: Branch = Branch::new(vec![Symbol::Production(DENSITY_STATEMENT.parse().unwrap())]);
    let strategy_statement: Branch = Branch::new(vec![Symbol::Production(STRATEGY_STATEMENT.parse().unwrap())]);
    let noise_statement: Branch = Branch::new(vec![Symbol::Production(NOISE_STATEMENT.parse().unwrap())]);
    let function_statement: Branch = Branch::new(vec![Symbol::Production(FUNCTION_STATEMENT.parse().unwrap())]);
    let declare_statement: Branch = Branch::new(vec![Symbol::Production(DECLARE_STATEMENT.parse().unwrap())]);
    let if_statement: Branch = Branch::new(vec![Symbol::Production(IF_STATEMENT.parse().unwrap())]);
    let while_statement: Branch = Branch::new(vec![Symbol::Production(WHILE_STATEMENT.parse().unwrap())]);
    let return_statement: Branch = Branch::new(vec![Symbol::Production(RETURN_STATEMENT.parse().unwrap())]);
    let prod: Production = Production::new(STATEMENT.parse().unwrap(), vec![
        import_statement,
        main_statement,
        density_statement,
        strategy_statement,
        noise_statement,
        function_statement,
        declare_statement,
        if_statement,
        while_statement,
        return_statement,
    ]);
    production.insert(STATEMENT.to_string(), prod);
}

/// Defines statements productions
fn statements(production: &mut HashMap<String, Production>) {
    let import: Symbol = Symbol::Token(Token::keyword(IMPORT));
    let ident: Symbol = Symbol::Token(Token::new(
        TokenKind::Identifier(IDENTIFIER.parse().unwrap()),
        IDENTIFIER.len(),
    ));
    let period: Symbol = Symbol::Token(Token::punctuation(PERIOD));
    let file_extension: Symbol = Symbol::Token(Token::keyword(FILE_EXTENSION));
    let eol: Symbol = Symbol::Token(Token::punctuation(EOL));
    let prod: Production = Production::new(
        IMPORT_STATEMENT.to_string(),
        vec![Branch::new(vec![import, ident, period, file_extension, eol])],
    );
    production.insert(IMPORT_STATEMENT.to_string(), prod);

    let function: Symbol = Symbol::Token(Token::keyword(FN));
    let main: Symbol = Symbol::Token(Token::keyword(MAIN));
    let l_brace: Symbol = Symbol::Token(Token::punctuation(L_BRACE));
    // let param: Symbol = Symbol::Production(PARAMETER.to_string());
    let r_brace: Symbol = Symbol::Token(Token::punctuation(R_BRACE));
    let block_expression: Symbol = Symbol::Production(BLOCK_EXPRESSION.parse().unwrap());
    let prod: Production = Production::new(
        MAIN.to_string(),
        vec![Branch::new(vec![main, l_brace,
                              // param,
                              r_brace, block_expression])],
    );
    production.insert(MAIN_STATEMENT.to_string(), prod);


    let density: Symbol = Symbol::Token(Token::keyword(DENSITY));
    let ident: Symbol = Symbol::Token(Token::new(
        TokenKind::Identifier(IDENTIFIER.parse().unwrap()),
        IDENTIFIER.len(),
    ));
    let l_brace: Symbol = Symbol::Token(Token::punctuation(L_BRACE));
    let r_brace: Symbol = Symbol::Token(Token::punctuation(R_BRACE));
    let block_expression: Symbol = Symbol::Production(BLOCK_EXPRESSION.parse().unwrap());
    let prod: Production = Production::new(
        DENSITY_STATEMENT.to_string(),
        vec![Branch::new(vec![density, ident, l_brace, r_brace, block_expression])],
    );
    production.insert(DENSITY_STATEMENT.to_string(), prod);


    let function: Symbol = Symbol::Token(Token::keyword(FN));
    let ident: Symbol = Symbol::Token(Token::new(
        TokenKind::Identifier(IDENTIFIER.parse().unwrap()),
        IDENTIFIER.len(),
    ));
    let l_brace: Symbol = Symbol::Token(Token::punctuation(L_BRACE));
    let parameters: Symbol = Symbol::Production(PARAMETER_LIST.parse().unwrap());
    let r_brace: Symbol = Symbol::Token(Token::punctuation(R_BRACE));
    let block_expression: Symbol = Symbol::Production(BLOCK_EXPRESSION.parse().unwrap());
    let prod: Production = Production::new(
        FUNCTION_STATEMENT.to_string(),
        vec![Branch::new(vec![function, ident, l_brace, parameters, r_brace, block_expression])],
    );
    production.insert(FUNCTION_STATEMENT.to_string(), prod);

    let ident: Symbol = Symbol::Token(Token::new(
        TokenKind::Identifier(IDENTIFIER.parse().unwrap()),
        IDENTIFIER.len(),
    ));
    let lets: Symbol = Symbol::Token(Token::keyword(LET));
    let assign: Symbol = Symbol::Token(Token::operator(ASSIGN));
    let colon: Symbol = Symbol::Token(Token::punctuation(COLON));
    let types: Symbol = Symbol::Production(TYPE.parse().unwrap());
    let expression: Symbol = Symbol::Production(EXPRESSION.parse().unwrap());
    let eol: Symbol = Symbol::Token(Token::punctuation(EOL));
    let prod: Production = Production::new(
        DECLARE_STATEMENT.to_string(),
        vec![Branch::new(vec![lets, ident, colon, types, assign, expression, eol])],
    );
    production.insert(DECLARE_STATEMENT.to_string(), prod);

    let ifs: Symbol = Symbol::Token(Token::keyword(IF));
    let bool_expr: Symbol = Symbol::Production(BINARY_EXPRESSION.parse().unwrap());
    let block_expr: Symbol = Symbol::Production(BLOCK_EXPRESSION.parse().unwrap());
    let else_stat: Symbol = Symbol::Production(ELSE_STATEMENT.parse().unwrap());
    let branch_else: Branch = Branch::new(
        vec![ifs, bool_expr, block_expr, else_stat],
    );

    let ifs: Symbol = Symbol::Token(Token::keyword(IF));
    let bool_expr: Symbol = Symbol::Production(BINARY_EXPRESSION.parse().unwrap());
    let block_expr: Symbol = Symbol::Production(BLOCK_EXPRESSION.parse().unwrap());
    let branch_if: Branch = Branch::new(
        vec![ifs, bool_expr, block_expr],
    );
    let prod: Production = Production::new(IF_STATEMENT.to_string(), vec![
        branch_else,
        branch_if]);
    production.insert(IF_STATEMENT.to_string(), prod);

    let els: Symbol = Symbol::Token(Token::keyword(ELSE));
    let block_expr: Symbol = Symbol::Production(BLOCK_EXPRESSION.parse().unwrap());
    let branch_else: Branch = Branch::new(vec![els, block_expr]);
    let prod: Production = Production::new(ELSE_STATEMENT.to_string(), vec![branch_else]);
    production.insert(ELSE_STATEMENT.to_string(), prod);

    let whiles: Symbol = Symbol::Token(Token::keyword(WHILE));
    let bool_expr: Symbol = Symbol::Production(BINARY_EXPRESSION.parse().unwrap());
    let block_expr: Symbol = Symbol::Production(BLOCK_EXPRESSION.parse().unwrap());
    let prod: Production = Production::new(WHILE_STATEMENT.to_string(), vec![
        Branch::new(vec![whiles, bool_expr, block_expr]),
    ]);

    production.insert(WHILE_STATEMENT.to_string(), prod);

    let returns: Symbol = Symbol::Token(Token::keyword(RETURN));
    let expr: Symbol = Symbol::Production(EXPRESSION.parse().unwrap());
    let eol: Symbol = Symbol::Token(Token::punctuation(EOL));
    let prod: Production = Production::new(
        RETURN_STATEMENT.to_string(), vec![
            Branch::new(vec![returns, expr, eol])
        ]);
    production.insert(RETURN_STATEMENT.to_string(), prod);
}

fn strategy_statement(production: &mut HashMap<String, Production>) {
    let strategy: Symbol = Symbol::Token(Token::keyword(STRATEGY));
    let identifier: Symbol = Symbol::Token(Token::identifier(IDENTIFIER));
    let l_brace: Symbol = Symbol::Token(Token::punctuation(L_BRACE));
    let parameter_list: Symbol = Symbol::Production(PARAMETER_LIST.parse().unwrap());
    let r_brace: Symbol = Symbol::Token(Token::punctuation(R_BRACE));
    let block_expression: Symbol = Symbol::Production(BLOCK_EXPRESSION.parse().unwrap());
    let branch: Branch = Branch::new(vec![
        strategy, identifier, l_brace, parameter_list, r_brace, block_expression]);
    let prod: Production = Production::new(STRATEGY_STATEMENT.to_string(), vec![branch]);
    production.insert(STRATEGY_STATEMENT.to_string(), prod);
}

fn noise_statement(production: &mut HashMap<String, Production>) {
    let noise: Symbol = Symbol::Token(Token::keyword(NOISE));
    let l_curly: Symbol = Symbol::Token(Token::punctuation(L_CURLY));
    let r_curly: Symbol = Symbol::Token(Token::punctuation(R_CURLY));
    let noise_block: Symbol = Symbol::Production(NOISE_BLOCK.to_string());
    let branch: Branch = Branch::new(vec![
        noise,
        l_curly,
        noise_block,
        r_curly]);
    let prod: Production = Production::new(NOISE_STATEMENT.to_string(), vec![branch]);
    production.insert(NOISE_STATEMENT.to_string(), prod);
}

fn noise_block(production: &mut HashMap<String, Production>) {
    let noise_declare: Symbol = Symbol::Production(NOISE_DECLARE.to_string());
    let noise_block: Symbol = Symbol::Production(NOISE_BLOCK.to_string());
    let branch0: Branch = Branch::new(vec![noise_declare.clone(), noise_block]);
    let branch1: Branch = Branch::new(vec![
        Symbol::Token(Token::empty())
    ]);

    let prod: Production = Production::new(NOISE_BLOCK.to_string(), vec![branch0, branch1]);
    production.insert(NOISE_BLOCK.to_string(), prod);
}
fn noise_declare(production: &mut HashMap<String, Production>) {
    let identifier: Symbol = Symbol::Token(Token::identifier(IDENTIFIER));
    let l_pointy: Symbol = Symbol::Token(Token::operator(LT));
    let r_pointy: Symbol = Symbol::Token(Token::operator(GT));
    let l_brace: Symbol = Symbol::Token(Token::punctuation(L_BRACE));
    let argument_list: Symbol = Symbol::Production(ARGUMENT_LIST.parse().unwrap());
    let r_brace: Symbol = Symbol::Token(Token::punctuation(R_BRACE));
    let eol: Symbol = Symbol::Token(Token::punctuation(EOL));
    let branch: Branch = Branch::new(vec![
        identifier.clone(),
        l_pointy,
        identifier,
        r_pointy,
        l_brace,
        argument_list,
        r_brace,
        eol
    ]);
    let prod: Production = Production::new(NOISE_DECLARE.to_string(), vec![branch]);
    production.insert(NOISE_DECLARE.to_string(), prod);
}

fn term(production: &mut HashMap<String, Production>) {
    let number: Symbol = Symbol::Token(Token::literal(NUMBER));
    let b1: Branch = Branch::new(vec![number]);
    let ident: Symbol = Symbol::Token(Token::new(
        TokenKind::Identifier(IDENTIFIER.parse().unwrap()),
        IDENTIFIER.len(),
    ));
    let b2: Branch = Branch::new(vec![ident]);
    let prod: Production = Production::new(
        TERM.to_string(), vec![
            b1, b2
        ],
    );
    production.insert(TERM.to_string(), prod);
}

/// Production for expression rule
fn expression(production: &mut HashMap<String, Production>) {
    // let array_expression: Branch = Branch::new(vec![Symbol::Production(ARRAY_EXPRESSION.to_string())]);
    let block_expression: Branch = Branch::new(vec![Symbol::Production(BLOCK_EXPRESSION.to_string())]);
    let vec_expression: Branch = Branch::new(vec![Symbol::Production(VEC_EXPRESSION.to_string())]);
    let array_expression: Branch = Branch::new(vec![Symbol::Production(ARRAY_EXPRESSION.to_string())]);
    let noise_expression: Branch = Branch::new(vec![Symbol::Production(NOISE_EXPRESSION.to_string())]);
    let call_expression: Branch = Branch::new(vec![Symbol::Production(CALL_EXPRESSION.to_string())]);
    let binary_expression: Branch = Branch::new(vec![Symbol::Production(BINARY_EXPRESSION.to_string())]);
    let unary_expression: Branch = Branch::new(vec![Symbol::Production(UNARY_EXPRESSION.to_string())]);
    let term: Branch = Branch::new(vec![Symbol::Production(TERM.to_string())]);
    let prod: Production = Production::new(EXPRESSION.to_string(), vec![
        block_expression,
        vec_expression,
        array_expression,
        noise_expression,
        call_expression,
        binary_expression,
        unary_expression,
        term,
    ]);
    production.insert(EXPRESSION.to_string(), prod);
}

/// Adds productions for individual expressions
fn expressions(production: &mut HashMap<String, Production>) {
    let l_curly: Symbol = Symbol::Token(Token::punctuation(L_CURLY));
    let statement_list: Symbol = Symbol::Production(STATEMENT_LIST.parse().unwrap());
    let r_curly: Symbol = Symbol::Token(Token::punctuation(R_CURLY));
    let block_expression: Branch = Branch::new(vec![l_curly, statement_list, r_curly]);
    production.insert(BLOCK_EXPRESSION.parse().unwrap(), Production::new(BLOCK_EXPRESSION.parse().unwrap(), vec![block_expression]));

    let identifier: Symbol = Symbol::Token(Token::new(TokenKind::Identifier(IDENTIFIER.to_string()), IDENTIFIER.len()));
    let l_brace: Symbol = Symbol::Token(Token::punctuation(L_BRACE));
    let argument_list: Symbol = Symbol::Production(ARGUMENT_LIST.parse().unwrap());
    let r_brace: Symbol = Symbol::Token(Token::punctuation(R_BRACE));
    let branch_arg: Branch = Branch::new(vec![identifier.clone(), l_brace.clone(), argument_list, r_brace.clone()]);
    let branch: Branch = Branch::new(vec![identifier, l_brace, r_brace]);
    production.insert(CALL_EXPRESSION.parse().unwrap(), Production::new(CALL_EXPRESSION.parse().unwrap(), vec![branch_arg, branch]));

    let branch0: Branch = Branch::new(vec![Symbol::Production(VEC_DECLARE.to_string())]);
    let branch1: Branch = Branch::new(vec![Symbol::Production(VEC_ACCESS.to_string())]);
    production.insert(VEC_EXPRESSION.parse().unwrap(), Production::new(VEC_EXPRESSION.parse().unwrap(), vec![branch0, branch1]));
}


/// Defines terminals
fn terminals(production: &mut HashMap<String, Production>) {
    // keywords
    production.insert(LET.parse().unwrap(), Production::keyword(LET, LET));
    production.insert(FN.parse().unwrap(), Production::keyword(FN, FN));
    production.insert(MAIN.parse().unwrap(), Production::keyword(MAIN, MAIN));
    production.insert(IMPORT.parse().unwrap(), Production::keyword(IMPORT, IMPORT));
    production.insert(DENSITY.parse().unwrap(), Production::keyword(DENSITY, DENSITY));
    production.insert(NOISE.parse().unwrap(), Production::keyword(NOISE, NOISE));
    production.insert(IF.parse().unwrap(), Production::keyword(IF, IF));
    production.insert(FOR.parse().unwrap(), Production::keyword(FOR, FOR));
    production.insert(ELSE.parse().unwrap(), Production::keyword(ELSE, ELSE));
    production.insert(WHILE.parse().unwrap(), Production::keyword(WHILE, WHILE));
    production.insert(BREAK.parse().unwrap(), Production::keyword(BREAK, BREAK));
    production.insert(RETURN.parse().unwrap(), Production::keyword(RETURN, RETURN));

    // punctuation
    production.insert(L_BRACE.parse().unwrap(), Production::punctuation(L_BRACE, L_BRACE));
    production.insert(R_BRACE.parse().unwrap(), Production::punctuation(R_BRACE, R_BRACE));
    production.insert(L_CURLY.parse().unwrap(), Production::punctuation(L_CURLY, L_CURLY));
    production.insert(R_CURLY.parse().unwrap(), Production::punctuation(R_CURLY, R_CURLY));
    production.insert(ASSIGN.parse().unwrap(), Production::punctuation(ASSIGN, ASSIGN));
    production.insert(EQ.parse().unwrap(), Production::punctuation(EQ, EQ));
    production.insert(NEQ.parse().unwrap(), Production::punctuation(NEQ, NEQ));
    production.insert(LT.parse().unwrap(), Production::punctuation(LT, LT));
    production.insert(LEQ.parse().unwrap(), Production::punctuation(LEQ, LEQ));
    production.insert(GT.parse().unwrap(), Production::punctuation(GT, GT));
    production.insert(GEQ.parse().unwrap(), Production::punctuation(GEQ, GEQ));
    production.insert(AND.parse().unwrap(), Production::punctuation(AND, AND));
    production.insert(OR.parse().unwrap(), Production::punctuation(OR, OR));
    production.insert(NOT.parse().unwrap(), Production::punctuation(NOT, NOT));
    production.insert(TRUE.parse().unwrap(), Production::punctuation(TRUE, TRUE));
    production.insert(FALSE.parse().unwrap(), Production::punctuation(FALSE, FALSE));
    production.insert(PLUS.parse().unwrap(), Production::punctuation(PLUS, PLUS));
    production.insert(MINUS.parse().unwrap(), Production::punctuation(MINUS, MINUS));
    production.insert(MULTI.parse().unwrap(), Production::punctuation(MULTI, MULTI));
    production.insert(DIV.parse().unwrap(), Production::punctuation(DIV, DIV));
    production.insert(MOD.parse().unwrap(), Production::punctuation(MOD, MOD));
    production.insert(EOL.parse().unwrap(), Production::punctuation(EOL, EOL));
    production.insert(EMPTY.parse().unwrap(), Production::new(EMPTY.parse().unwrap(),
                                                              vec![Branch::new(
                                                                  vec![Symbol::Token(Token::empty())]
                                                              )]));
}

fn vec(production: &mut HashMap<String, Production>) {
    let l_brace: Symbol = Symbol::Token(Token::punctuation(L_BRACE));
    let term: Symbol = Symbol::Production(TERM.to_string());
    let comma: Symbol = Symbol::Token(Token::punctuation(COMMA));
    let r_brace: Symbol = Symbol::Token(Token::punctuation(R_BRACE));
    let branch: Branch = Branch::new(vec![
        l_brace, term.clone(), comma.clone(), term.clone(), comma, term, r_brace
    ]);
    production.insert(VEC_DECLARE.to_string(), Production::new(VEC_DECLARE.to_string(), vec![
        branch
    ]));
    let identifier: Symbol = Symbol::Token(Token::new(TokenKind::Identifier(IDENTIFIER.to_string()), IDENTIFIER.len()));
    let period: Symbol = Symbol::Token(Token::punctuation(HASHTAG));
    let zero: Symbol = Symbol::Token(Token::literal(ZERO));
    let one: Symbol = Symbol::Token(Token::literal(ONE));
    let two: Symbol = Symbol::Token(Token::literal(TWO));
    let branch0: Branch = Branch::new(vec![
        identifier.clone(), period.clone(), zero
    ]);
    let branch1: Branch = Branch::new(vec![
        identifier.clone(), period.clone(), one
    ]);
    let branch2: Branch = Branch::new(vec![
        identifier, period, two
    ]);
    production.insert(VEC_ACCESS.to_string(), Production::new(VEC_ACCESS.to_string(), vec![
        branch0, branch1, branch2
    ]));
}

fn array_expression(production: &mut HashMap<String, Production>) {
    let array_declare: Symbol = Symbol::Production(ARRAY_DECLARE.to_string());
    let array_access: Symbol = Symbol::Production(ARRAY_ACCESS.to_string());
    let branch: Branch = Branch::new(vec![
        array_declare
    ]);
    let branch1: Branch = Branch::new(vec![
        array_access
    ]);
    let prod: Production = Production::new(ARRAY_EXPRESSION.to_string(),
                                           vec![branch, branch1],
    );
    production.insert(ARRAY_EXPRESSION.to_string(), prod);
}
fn array_declare(production: &mut HashMap<String, Production>) {
    let l_square: Symbol = Symbol::Token(Token::punctuation(L_SQUARE));
    let array_arguments: Symbol = Symbol::Production(ARRAY_ARGUMENTS.to_string());
    let r_square: Symbol = Symbol::Token(Token::punctuation(R_SQUARE));
    let branch: Branch = Branch::new(vec![
        l_square, array_arguments, r_square
    ]);
    let prod: Production = Production::new(ARRAY_DECLARE.to_string(), vec![branch]);
    production.insert(ARRAY_DECLARE.to_string(), prod);
}
fn array_arguments(production: &mut HashMap<String, Production>) {
    let binary_expression: Symbol = Symbol::Production(BINARY_EXPRESSION.to_string());
    let comma: Symbol = Symbol::Token(Token::punctuation(COMMA));
    let array_arguments: Symbol = Symbol::Production(ARRAY_ARGUMENTS.to_string());
    let b0: Branch = Branch::new(vec![binary_expression.clone(), comma, array_arguments]);
    let b1: Branch = Branch::new(vec![binary_expression]);
    let b2: Branch = Branch::new(vec![
        Symbol::Token(Token::new(TokenKind::Empty, 0))
    ]);
    let prod: Production = Production::new(ARRAY_ARGUMENTS.to_string(), vec![b0, b1, b2]);
    production.insert(ARRAY_ARGUMENTS.to_string(), prod);
}
fn array_access(production: &mut HashMap<String, Production>) {
    let ident: Symbol = Symbol::Token(Token::new(
        TokenKind::Identifier(IDENTIFIER.parse().unwrap()),
        IDENTIFIER.len(),
    ));
    let l_square: Symbol = Symbol::Token(Token::punctuation(L_SQUARE));
    let binary_expression: Symbol = Symbol::Production(BINARY_EXPRESSION.to_string());
    let r_square: Symbol = Symbol::Token(Token::punctuation(R_SQUARE));
    let b0: Branch = Branch::new(vec![ident, l_square, binary_expression, r_square]);
    let prod: Production = Production::new(ARRAY_ACCESS.to_string(), vec![b0]);
    production.insert(ARRAY_ACCESS.to_string(), prod);
}

fn noise_expression(production: &mut HashMap<String, Production>) {
    let ident: Symbol = Symbol::Token(Token::new(
        TokenKind::Identifier(IDENTIFIER.parse().unwrap()),
        IDENTIFIER.len(),
    ));
    let lt: Symbol = Symbol::Token(Token::operator(LT));
    let binary_expression: Symbol = Symbol::Production(ARRAY_ARGUMENTS.to_string());
    let gt: Symbol = Symbol::Token(Token::operator(GT));
    let branch: Branch = Branch::new(vec![ident, lt, binary_expression, gt]);
    let prod: Production = Production::new(NOISE_EXPRESSION.to_string(), vec![branch]);
    production.insert(NOISE_EXPRESSION.to_string(), prod);
}

/// Binary expression production
fn binary_expression(production: &mut HashMap<String, Production>) {
    let term: Symbol = Symbol::Production(TERM.to_string());
    let binary_operator: Symbol = Symbol::Production(BINARY_OPERATOR.to_string());
    let binary_expression: Symbol = Symbol::Production(BINARY_EXPRESSION.to_string());

    let branch0: Branch = Branch::new(vec![term.clone(), binary_operator, binary_expression]);
    let branch1: Branch = Branch::new(vec![term]);
    let prod: Production = Production::new(BINARY_EXPRESSION.to_string(), vec![branch0, branch1]);
    production.insert(BINARY_EXPRESSION.to_string(), prod);
}

/// Binary operator production
fn binary_operator(production: &mut HashMap<String, Production>) {
    let plus: Branch = Branch::operator(PLUS);
    let minus: Branch = Branch::operator(MINUS);
    let multi: Branch = Branch::operator(MULTI);
    let div: Branch = Branch::operator(DIV);
    let modulo: Branch = Branch::operator(MOD);

    let eq: Branch = Branch::operator(EQ);
    let neq: Branch = Branch::operator(NEQ);
    let lt: Branch = Branch::operator(LT);
    let leq: Branch = Branch::operator(LEQ);
    let gt: Branch = Branch::operator(GT);
    let geq: Branch = Branch::operator(GEQ);
    let and: Branch = Branch::operator(AND);
    let or: Branch = Branch::operator(OR);

    let prod: Production = Production::new(BINARY_OPERATOR.to_string(), vec![
        plus, minus, multi, div, modulo, eq, neq, lt, leq, gt, geq, and, or
    ]);
    production.insert(BINARY_OPERATOR.to_string(), prod);
}
/// Unary expression production
fn unary_expression(production: &mut HashMap<String, Production>) {
    let unary_operator: Symbol = Symbol::Production(UNARY_OPERATOR.to_string());
    let expression: Symbol = Symbol::Production(EXPRESSION.to_string());
    let branch: Branch = Branch::new(vec![unary_operator, expression]);
    let prod: Production = Production::new(UNARY_EXPRESSION.to_string(), vec![branch]);
    production.insert(UNARY_EXPRESSION.to_string(), prod);
}
/// Unary operator production
fn unary_operator(production: &mut HashMap<String, Production>) {
    let minus: Branch = Branch::operator(MINUS);
    let not: Branch = Branch::operator(NOT);
    let prod: Production = Production::new(UNARY_OPERATOR.to_string(), vec![
        minus, not
    ]);
    production.insert(UNARY_OPERATOR.to_string(), prod);
}


pub fn grammar() -> Grammar {
    let mut productions: HashMap<String, Production> = HashMap::new();
    program(&mut productions);
    types(&mut productions);
    term(&mut productions);
    parameter(&mut productions);
    parameter_list(&mut productions);
    statement_list(&mut productions);

    strategy_statement(&mut productions);
    noise_statement(&mut productions);
    noise_block(&mut productions);
    noise_declare(&mut productions);
    noise_expression(&mut productions);

    array_expression(&mut productions);
    array_declare(&mut productions);
    array_arguments(&mut productions);
    array_access(&mut productions);

    argument_list(&mut productions);
    argument(&mut productions);
    statement(&mut productions);
    statements(&mut productions);
    expression(&mut productions);
    expressions(&mut productions);
    binary_expression(&mut productions);
    binary_operator(&mut productions);
    unary_expression(&mut productions);
    unary_operator(&mut productions);
    terminals(&mut productions);
    vec(&mut productions);
    Grammar::new(productions)
}

