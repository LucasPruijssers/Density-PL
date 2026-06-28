use crate::compiler::compiler::{compile, CompilationError, Context, Scaling};
use crate::compiler::constants::*;
use crate::compiler::lexer::*;
use crate::compiler::parser::*;
use crate::parse::model::{NormalNoise, NormalNoiseType};
use crate::spmt::model::Name::{Anonymous, Prefixed};
use crate::spmt::model::{BinaryOperator, DensityFunction, DensityFunctionRef, DensityInput, Expression, Function, FunctionRef, Name, Statement, UnaryOperator, Var, Variable, VariableType};
use crate::transform_spmt::noise::*;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use tungsten_wg::spmt::model::PermutationTableInput;
use tungsten_wg::transform_spmt::density::make_rpos3;
use tungsten_wg::transform_spmt::newvar;

/// Generates SPMT by recursively visiting each AST tree node.
/// Because functions are defined at the "highest" scope, all the declarations or usages they have
/// are stored on stacks (See Context struct). These are cleared after the function definition
/// is complete.
pub fn generate_spmt<'m>(ast: AST, context: &mut Context) {
    if let AST::Node(node) = ast {
        visit_program(&node, context);
    } else {
        panic!("[GENERATION ERROR] Program cannot be a leaf")
    }
}
/// Visits Program grammar rule
fn visit_program<'m>(program: &Node, context: &mut Context<'m>) {
    for child_ast in &program.children {
        if let AST::Node(child_node) = child_ast {
            match child_node.name.as_str() {
                IMPORT_STATEMENT => { visit_import_statement(child_node, context); }
                MAIN_STATEMENT => { visit_main_statement(child_node, context) }
                DENSITY_STATEMENT => { visit_density_statement(child_node, context) }
                STRATEGY_STATEMENT => { visit_strategy_statement(child_node, context) }
                NOISE_STATEMENT => { visit_noise_statement(child_node, context) }
                FUNCTION_STATEMENT => { visit_function_statement(child_node, context) }
                _ => {
                    context.errors.push(CompilationError::new(
                        format!("Unknown expression entered expression visitor: {}", child_node.name.as_str()).as_str(),
                        "Inspect the AST to see what went wrong.",
                    ));
                }
            }
        } else {
            panic!("[GENERATION ERROR] Illegal program statement. \n\
            Cannot put a literal outside of function body.\
            Consider putting your code inside a function.")
        }
    }
}
/// ==================================================================
///                             STATEMENTS
/// ==================================================================

/// Visits an import statement and attempts to compile the imported file.
/// Its contents are added to the compilation context.
fn visit_import_statement(statement: &Node, context: &mut Context) {
    let mut file_path: String = String::new();
    match statement.children.get(0).unwrap() {
        AST::Leaf(leaf) => {
            if let TokenKind::Identifier(file_name) = &leaf.kind {
                file_path = file_name.clone();
            } else {
                let error: CompilationError = CompilationError {
                    message: format!(
                        "Code generation failed: import identifier has a malformed token type: {:?}",
                        leaf.kind
                    ),
                    advice: String::from("Check AST's import structure"),
                };
                context.errors.push(error);
                return;
            }
        }
        AST::Node(node) => {
            let error: CompilationError = CompilationError {
                message: String::from("Code generation failed: malformed import AST"),
                advice: String::from("Check the AST's import structure"),
            };
            context.errors.push(error);
            return;
        }
    }

    let declared_imports: &mut HashSet<String> = &mut context.declared_imports;
    if (declared_imports.contains(file_path.as_str())) {
        context.errors.push(CompilationError::new(&format!(
            "Attempted to import '{}', but it is already imported.",
            file_path
        ), "Remove the duplicate import statement."));
        return;
    } else {
        declared_imports.insert(file_path.clone());
    }

    let full_path: PathBuf = PathBuf::from(BASE_FILE_PATH_STRING)
        .join(file_path)
        .with_extension(FILE_EXTENSION);
    compile(full_path.as_path(), context);
}

/// Collects DensityInputs from the density stack and clears the stack.
fn get_density_inputs<'m>(context: &mut Context<'m>) -> Vec<DensityInput<'m>> {
    std::mem::take(&mut context.density_input_stack)
}

/// Collects variables from the variable stack and clears the stack.
fn get_variables<'m>(context: &mut Context<'m>) -> Vec<Var<'m>> {
    let identifiers: Vec<String> = std::mem::take(&mut context.variables_stack);
    let mut variables: Vec<Var<'m>> = Vec::new();
    for identifier in identifiers {
        variables.push(context.declared_variables.get(identifier.as_str()).cloned().unwrap());
    }
    variables
}

fn get_function_calls<'m>(context: &mut Context<'m>) -> Vec<FunctionRef<'m>> {
    std::mem::take(&mut context.functions_stack)
}

/// Visits main statement and makes a main density function
fn visit_main_statement<'m>(statement: &Node, context: &mut Context<'m>) {
    context.compiling_function_name = Some(MAIN.to_string());
    if let AST::Node(node) = statement.children.get(0).unwrap() {
        let body = visit_block_expression(node, context);


        let density_inputs: Vec<DensityInput> = get_density_inputs(context);
        let variables = get_variables(context);
        let helper_functions: Vec<FunctionRef> = get_function_calls(context);

        let density_function: DensityFunction = DensityFunction {
            canonical_name: Some(FINAL_DENSITY.to_string()),
            density_inputs,
            permutation_table_inputs: vec![],
            body,
            variables,
            helper_functions,
            constants: vec![],
        };
        let density_function_ref: DensityFunctionRef = DensityFunctionRef::new(
            context.arena.alloc(density_function),
        );
        context.density_functions.insert(MAIN.to_string(), density_function_ref);
        context.main_density_functions.insert(MAIN.to_string(), (density_function_ref, context.dimensions));
    }
}

fn visit_density_statement<'m>(statement: &Node, context: &mut Context<'m>) {
    // first is identifier
    // block expr
    let identifier = visit_identifier(statement.children.get(0).unwrap());
    if let AST::Node(child_node) = statement.children.last().unwrap() {
        let body: Vec<Statement> = visit_block_expression(child_node, context);

        let density_inputs: Vec<DensityInput> = get_density_inputs(context);
        let variables = get_variables(context);
        let helper_functions: Vec<FunctionRef> = get_function_calls(context);

        let density_function: DensityFunction = DensityFunction {
            canonical_name: Some(identifier.clone()),
            density_inputs,
            permutation_table_inputs: vec![],
            body,
            variables,
            helper_functions,
            constants: vec![],
        };
        context.density_functions.insert(
            identifier, DensityFunctionRef::new(context.arena.alloc(density_function)),
        );
    }
}

/// Out of scope for bachelor thesis, but can be implemented in the future
fn visit_strategy_statement<'m>(statement: &Node, context: &mut Context<'m>) {}


fn visit_noise_statement(statement: &Node, context: &mut Context) {
    // Each noise statement has noise declarations as children
    for child in &statement.children {
        if let AST::Node(child_node) = child {
            visit_noise_declare(child_node, context);
        } else {
            context.errors.push(CompilationError::new(
                "Noise block contains a leaf, which should be impossible.",
                "Check the AST and see what type is there.",
            ))
        }
    }
}
/// Gets amplitudes from ArrayLiteral
fn get_amplitudes(expression: &Expression, context: &mut Context) -> Vec<f64> {
    match expression {
        Expression::ArrayLiteral(expressions) => {
            expressions
                .into_iter()
                .map(|x| match x {
                    Expression::Float(f) => f.clone() as f64,
                    Expression::Double(f) => f.clone(),
                    _ => {
                        context.errors.push(CompilationError::new(
                            format!("Amplitude is an incorrect type: {:?}", x).as_str(),
                            "Consider changing the type, or if this is correct, change the get_amplitude function",
                        ));
                        0.0
                    }
                }).collect::<Vec<_>>()
        }
        _ => {
            context.errors.push(CompilationError::new(
                format!("Incorrect expression passed to get_amplitudes: {:?}", expression).as_str(),
                "Check the get_amplitude",
            ));
            vec![]
        }
    }
}
/// Gets the first octave from an expression
fn get_octave(expression: &Expression, context: &mut Context) -> i32 {
    match expression {
        Expression::Double(f) => f.round() as i32,
        Expression::Float(f) => f.round() as i32,
        Expression::Int(i) => *i,
        Expression::Long(i) => *i as i32,
        _ => panic!("is not float"),
    }
}
fn get_vec(expression: &Expression) -> (f64, f64, f64) {
    match expression {
        Expression::Construct { t, args } => {
            match args.as_slice() {
                [
                Expression::Double(x),
                Expression::Double(y),
                Expression::Double(z),
                ] => {
                    return (*x as f64, *y as f64, *z as f64);
                }
                [
                Expression::Float(x),
                Expression::Float(y),
                Expression::Float(z),
                ] => {
                    return (*x as f64, *y as f64, *z as f64);
                }
                _ => { panic!("Nuh uh") }
            }
        }
        _ => panic!("Invalid vec expression")
    }
}

fn visit_noise_declare<'a>(statement: &Node, context: &mut Context) {
    // Child 1 and 3 are technically operators and are thus are not pruned
    // Consequently, they are a part of the AST.
    let ident_ast = statement.children.get(0).unwrap();
    let identifier: String = visit_identifier(ident_ast);

    if context.declared_noise.contains_key(&identifier) {
        context.errors.push(CompilationError::new(
            &format!("Duplicate noise declaration: {}", identifier),
            "Consider removing or renaming the noise declaration.",
        ))
    }
    let mut arguments: Vec<Expression> = Vec::new();
    // Visiting all the arguments of the Noise function
    if statement.children.len() > 4 {
        for child in &statement.children[4..] {
            if let Some(expression) = visit_argument(child, context) {
                arguments.push(expression);
            } else {
                context.errors.push(CompilationError::new(
                    "Could not add invalid expression to struct",
                    "Inspect whether the arguments of the noise declaration are valid.",
                ))
            }
        }
    }

    // Design-wise, strategies should have a variable number of arguments
    // However, because the strategy is hardcoded as DoubleOctavePerlin, its arguments are constant too.

    if arguments.len() != NUMBER_OF_DENSITY_ARGUMENTS {
        context.errors.push(CompilationError::new(
            format!("Currently, Density only supports DoubleOctavePerlinNoise. \
            \n You provided the following arguments: \
            \n{:?}\
            \n length:{}", arguments, arguments.len()).as_str(),
            ("Consider adding exactly the following arguments: \
            \n  First argument: amplitude -> [f64]\
            \n  Second argument: first_octave -> [i32]\
            \n  Third argument: origin scaling -> vec3\
            \n  Fourth argument: position scaling -> vec3"),
        ));
        return;
    }
    let normal_noise_type: NormalNoiseType = NormalNoiseType {
        amplitudes: get_amplitudes(arguments.get(0).unwrap(), context),
        first_octave: get_octave(arguments.get(1).unwrap(), context),
    };

    let normal_noise: NormalNoise = context.arena.alloc(normal_noise_type);
    let permutation_name = identifier.as_str();
    let cname: String = permutation_name.to_string();
    let origin_scale: (f64, f64, f64) = get_vec(arguments.get(2).unwrap());
    let position_scale: (f64, f64, f64) = get_vec(arguments.get(3).unwrap());

    let (function, permutation_tables) = lower_normal_noise(
        context.arena,
        normal_noise,
        permutation_name,
        cname,
        origin_scale,
        position_scale,
        true,
    );
    let density_function = DensityFunction {
        body: function.body,
        canonical_name: function.canonical_name,
        density_inputs: vec![],
        permutation_table_inputs: permutation_tables,
        variables: function.variables,
        helper_functions: vec![],
        constants: vec![],
    };
    let density_function_ref: DensityFunctionRef = DensityFunctionRef::new(
        context.arena.alloc(density_function)
    );
    context.declared_noise.insert(permutation_name.to_string(), (
        density_function_ref.clone(), Scaling::new(origin_scale, position_scale),));
    context.density_functions.insert(permutation_name.to_string(), density_function_ref);
}
fn get_parameters<'a>(statement: &Node, context: &mut Context<'a>) -> Vec<Var<'a>> {
    let mut parameters: Vec<Var> = Vec::new();
    for child in &statement.children[1..statement.children.len() - 1] {
        if let AST::Node(child_node) = child {
            parameters.push(visit_parameter(child_node, context).unwrap());
        }
    }
    parameters
}
fn visit_function_statement<'a>(statement: &Node, context: &mut Context<'a>) {
    let identifier: String = visit_identifier(statement.children.get(0).unwrap());
    if context.functions.contains_key(&identifier) {
        context.errors.push(CompilationError::new(
            &format!("Duplicate function declaration: {}", identifier),
            "Consider removing or renaming the function declaration.",
        ));
        return;
    }

    let parameters: Vec<Var>;
    if statement.children.len() > 2 { // has parameters
        parameters = get_parameters(statement, context);
    } else {
        parameters = vec![];
    }
    let mut body: Vec<Statement> = Vec::new();
    if let AST::Node(node) = statement.children.last().unwrap() {
        body = visit_block_expression(&node, context)
    }
    // Density and function calls are not required here, but stack should be cleared to be safe.
    let _: Vec<DensityInput> = get_density_inputs(context);
    let variables = get_variables(context);
    let _: Vec<FunctionRef> = get_function_calls(context);

    let function = Function {
        canonical_name: Some(identifier.clone()),
        parameters,
        body,
        variables,
        return_type: VariableType::DensityInput,
    };
    let function_ref: FunctionRef = FunctionRef::new(context.arena.alloc(function));
    context.functions.insert(identifier, function_ref);
}
fn visit_declare_statement<'a>(statement: &Node, context: &mut Context<'a>) -> Option<Statement<'a>> {
    let declared_variables: &mut HashMap<String, Var> = &mut context.declared_variables;
    let identifier: String = visit_identifier(statement.children.get(0).unwrap());
    let var_type: VariableType = visit_type(statement.children.get(1).unwrap());

    let variable: Variable = Variable { name: Name::Named(identifier.clone()), t: var_type };
    let variable_ref: &Variable = context.arena.alloc(variable);
    let var: Var = Var::new(variable_ref);

    if declared_variables.contains_key(&identifier) {
        context.errors.push(CompilationError::new(
            &format!("Duplicate declaration: {}", identifier),
            "Rename variable declaration.",
        ));
        return None;
    } else {
        declared_variables.insert(identifier.clone(), var);
    }
    let expression = statement.children.get(2).unwrap();
    let expression: Expression = visit_expression(expression, context)?;
    context.variables_stack.push(identifier);
    Some(Statement::Assign { target: var, value: expression.clone() })
}
/// Visits if statement
fn visit_if_statement<'a>(statement: &Node, context: &mut Context<'a>) -> Option<Statement<'a>> {
    let condition: Expression;
    let mut then_branch: Vec<Statement<'a>> = Vec::new();
    let mut else_branch: Vec<Statement<'a>> = Vec::new();
    if let AST::Node(node) = statement.children.get(0).unwrap() {
        condition = visit_binary_expression(node, context).unwrap();
    } else {
        return None;
    }
    if let AST::Node(node) = statement.children.get(1).unwrap() {
        then_branch = visit_block_expression(node, context);
    }
    //optional else
    if statement.children.len() > 2 {
        if let AST::Node(node) = statement.children.get(2).unwrap() {
            else_branch = visit_block_expression(node, context);
        }
    }
    Some(Statement::If {
        condition,
        then_branch,
        else_branch,
    })
}


/// Visits while statement
fn visit_while_statement<'a>(statement: &Node, context: &mut Context<'a>) -> Option<Statement<'a>> {
    if let AST::Node(node) = statement.children.get(0).unwrap() {
        if let binary = visit_binary_expression(node, context).unwrap() {
            if let AST::Node(node) = statement.children.get(1).unwrap() {
                let block = visit_block_expression(node, context);
                Some(Statement::While {
                    condition: binary,
                    body: block,
                })
            } else {
                context.errors.push(CompilationError::new(
                    "Something went wrong. idk man",
                    "Inspect whether the block expression can be declared before it.",
                ));
                None
            }
        } else {
            context.errors.push(CompilationError::new(
                "Something went wrong. idk man",
                "Inspect whether the block expression can be declared before it.",
            ));
            None
        }
    } else {
        context.errors.push(CompilationError::new(
            "Something went wrong. idk man",
            "Inspect whether the block expression can be declared before it.",
        ));
        None
    }
}
/// Visits return statement
fn visit_return_statement<'a>(statement: &Node, context: &mut Context<'a>) -> Option<Statement<'a>> {
    // not always binary
    if let Some(expression) = visit_expression(statement.children.get(0).unwrap(), context) {
        Some(Statement::Return(expression))
    } else {
        context.errors.push(CompilationError::new(
            format!("Cannot generate return, visit_expression returned None: {}", statement).as_str(),
            "Inspect where visit_expression could have breaked.",
        ));
        None
    }
}
/// ==================================================================
///                             EXPRESSIONS
/// ==================================================================
fn visit_expression<'a>(node: &AST, context: &mut Context<'a>) -> Option<Expression<'a>> {
    if let AST::Node(expression) = node {
        match expression.name.as_str() {
            VEC_EXPRESSION => { visit_vec_expression(expression, context) }
            ARRAY_EXPRESSION => { visit_array_expression(expression, context) }
            NOISE_EXPRESSION => { visit_noise_expression(expression, context) }
            CALL_EXPRESSION => { visit_call_expression(expression, context) }
            BINARY_EXPRESSION => { visit_binary_expression(expression, context) }
            UNARY_EXPRESSION => { visit_unary_expression(expression, context) }
            _ => {
                context.errors.push(CompilationError::new(
                    format!("Unknown expression entered expression visitor: {}", expression.name.as_str()).as_str(),
                    "Inspect the AST to see what went wrong.",
                ));
                None
            }
        }
    } else {
        panic!("Cannot visit a leaf expression. ");
    }
}
fn visit_block_expression<'a>(statement: &Node, context: &mut Context<'a>) -> Vec<Statement<'a>> {
    let mut statements: Vec<Statement> = Vec::new();
    for child in &statement.children {
        if let AST::Node(node) = child {
            match node.name.as_str() {
                DECLARE_STATEMENT => {
                    if let Some(statement) = visit_declare_statement(node, context) {
                        statements.push(statement);
                    }
                }
                IF_STATEMENT => if let Some(statement) = visit_if_statement(node, context) {
                    statements.push(statement);
                }
                WHILE_STATEMENT => if let Some(statement) = visit_while_statement(node, context) {
                    statements.push(statement);
                }
                RETURN_STATEMENT => if let Some(statement) = visit_return_statement(node, context) {
                    statements.push(statement);
                }
                _ => {
                    context.errors.push(CompilationError::new(
                        format!("Unknown or illegal statement found in block expression: {}", node).as_str(),
                        "Inspect the AST to see what went wrong.",
                    ))
                }
            }
        }
    }

    statements
}

/// Vec declaration
fn visit_vec_expression<'a>(expression: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    if let AST::Node(expression) = expression.children.get(0).unwrap() {
        match expression.name.as_str() {
            VEC_DECLARE => {
                visit_vec_declare(expression, context)
            }
            VEC_ACCESS => { visit_vec_access(expression, context) }
            _ => {
                context.errors.push(CompilationError::new(
                    "Illegal body in vec expression.",
                    "Inspect the AST to see what went wrong.",
                ));
                None
            }
        }
    } else {
        context.errors.push(CompilationError::new(
            "Illegal body in vec expression.",
            "Inspect the AST to see what went wrong.",
        ));

        None
    }
}
fn is_float(s: &str) -> bool {
    s.parse::<f64>().is_ok()
}
/// Checks whether an expression evaluates to an integer or a float.
fn check_number(expression: Expression) -> Option<VariableType> {
    match expression {
        Expression::Variable(var) => {
            match var.t {
                VariableType::F64 => Some(VariableType::F64),
                VariableType::F32 => Some(VariableType::F32),
                VariableType::I32 => Some(VariableType::I32),
                VariableType::I64 => Some(VariableType::I64),
                _ => None
            }
        }
        Expression::Int(_) => Some(VariableType::I32),
        Expression::Float(_) => Some(VariableType::F32),
        Expression::Long(_) => Some(VariableType::I64),
        Expression::Double(_) => Some(VariableType::F64),
        _ => None
    }
}
fn visit_vec_declare<'a>(expression: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    // Vec contains three children that are all literal integers
    let mut expressions: Vec<Expression> = Vec::new();
    for child in &expression.children {
        if let Some(literal) = visit_term(child, context) {
            expressions.push(literal);
        }
    }
    let first_type = expressions
        .first()
        .and_then(|e| check_number(e.clone()));

    let all_same_type = match first_type {
        Some(ref t) => expressions
            .iter()
            .all(|e| check_number(e.clone()).as_ref() == Some(t)),
        None => false,
    };
    if !all_same_type {
        context.errors.push(CompilationError::new(
            "Terms in vec/pos expression do not share the same type.",
            "Assign them the same type.",
        ));
        return None;
    }

    if expressions.len() == 3 {
        if let Some(v_type) = check_number(expressions.get(0)?.clone()) {
            match v_type {
                VariableType::F64 => {
                    Some(Expression::Construct {
                        t: VariableType::Vec3,
                        args: expressions,
                    })
                }
                VariableType::F32 => {
                    Some(Expression::Construct {
                        t: VariableType::Vec3,
                        args: expressions,
                    })
                }
                VariableType::I32 => {
                    Some(Expression::Construct {
                        t: VariableType::Pos3,
                        args: expressions,
                    })
                }
                VariableType::I64 => {
                    Some(Expression::Construct {
                        t: VariableType::Pos3,
                        args: expressions,
                    })
                }
                _ => {
                    context.errors.push(CompilationError::new(
                        format!("Variable type not supported for vec:{:?}", v_type).as_str(),
                        "Consider using a different type",
                    ));
                    None
                }
            }
        } else {
            context.errors.push(CompilationError::new(
                "Unknown variable type",
                "Inspect the AST to see what went wrong.",
            ));
            None
        }
    } else {
        context.errors.push(CompilationError::new(
            format!("Incorrect number of vec/pos3 arguments. \n Expected: {} \n Actual: {} \n {:?}", 3, expressions.len(), expressions).as_str(),
            "Check if the number of arguments are correct",
        ));
        None
    }
}
fn visit_vec_access<'a>(statement: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    let identifier: String = visit_identifier(statement.children.get(0).unwrap());
    let literal: String;
    match statement.children.get(1).unwrap() {
        AST::Leaf(leaf) => {
            if let TokenKind::Literal(number) = &leaf.kind {
                literal = number.to_string();
            } else {
                return None;
            }
        }
        _ => {
            context.errors.push(CompilationError::new(
                "Vector access literal is invalid",
                "Change it.",
            ));
            return None;
        }
    }

    if let Some(var) = context.declared_variables.get(&identifier) {
        if var.t == VariableType::Vec3 {
            match literal.as_str() {
                ZERO => {
                    Some(Expression::Field {
                        base: Box::from(Expression::Variable(*context.declared_variables.get(&identifier).unwrap())),
                        field: String::from("x"),
                        type_of_field: VariableType::F32,
                        known_idnex: Some(0),
                    })
                }
                ONE => {
                    Some(Expression::Field {
                        base: Box::from(Expression::Variable(*context.declared_variables.get(&identifier).unwrap())),
                        field: String::from("y"),
                        type_of_field: VariableType::F32,
                        known_idnex: Some(1),
                    })
                }
                TWO => {
                    Some(Expression::Field {
                        base: Box::from(Expression::Variable(*context.declared_variables.get(&identifier).unwrap())),
                        field: String::from("z"),
                        type_of_field: VariableType::F32,
                        known_idnex: Some(1),
                    })
                }
                _ => {
                    context.errors.push(CompilationError::new(
                        format!("Illegal visit argument: {}", literal).as_str(),
                        "Inspect the AST to see what went wrong.",
                    ));
                    None
                }
            }
        } else if var.t == VariableType::Pos3 {
            match literal.as_str() {
                ZERO => {
                    Some(Expression::Field {
                        base: Box::from(Expression::Variable(*context.declared_variables.get(&identifier).unwrap())),
                        field: String::from("x"),
                        type_of_field: VariableType::I32,
                        known_idnex: Some(0),
                    })
                }
                ONE => {
                    Some(Expression::Field {
                        base: Box::from(Expression::Variable(*context.declared_variables.get(&identifier).unwrap())),
                        field: String::from("y"),
                        type_of_field: VariableType::I32,
                        known_idnex: Some(1),
                    })
                }
                TWO => {
                    Some(Expression::Field {
                        base: Box::from(Expression::Variable(*context.declared_variables.get(&identifier).unwrap())),
                        field: String::from("z"),
                        type_of_field: VariableType::I32,
                        known_idnex: Some(2),
                    })
                }
                _ => {
                    context.errors.push(CompilationError::new(
                        format!("Illegal visit argument: {}", literal).as_str(),
                        "Inspect the AST to see what went wrong.",
                    ));
                    None
                }
            }
        } else {
            context.errors.push(CompilationError::new(
                format!("Attempted vec access on a variable with a different type: {}", identifier).as_str(),
                "Redefine the type or consider not doing that.",
            ));
            None
        }
    } else {
        context.errors.push(CompilationError::new(
            format!("Attempted vec access to undeclared variable:{}", identifier).as_str(),
            "Consider defining it.",
        ));
        None
    }
}

fn visit_array_expression<'a>(expression: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    match expression.children.get(0).unwrap() {
        AST::Node(expression) => {
            match expression.name.as_str() {
                ARRAY_DECLARE => { visit_array_declare(expression, context) }
                ARRAY_ACCESS => { visit_array_access(expression, context) }
                _ => {
                    context.errors.push(CompilationError::new(
                        "Illegal expression in array expression.",
                        "Inspect the AST to see what went wrong.",
                    ));
                    None
                }
            }
        }
        _ => {
            context.errors.push(CompilationError::new(
                "Illegal body in array expression.",
                "Inspect the AST to see what went wrong.",
            ));
            None
        }
    }
}
fn visit_array_access<'a>(expression: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    let identifier: String = visit_identifier(expression.children.get(0).unwrap());
    let array: Var = *context.declared_variables.get(&identifier).unwrap();
    if let Some(expression) = visit_binary_expression(expression, context) {
        Some(Expression::ArrayAccess {
            array: Box::from(Expression::Variable(array)),
            index: Box::from(expression),
        })
    } else {
        None
    }
}
fn visit_array_declare<'a>(expression: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    let mut expressions: Vec<Expression> = Vec::new();
    for child in &expression.children {
        if let Some(literal) = visit_expression(child, context) {
            expressions.push(literal);
        }
    }
    if expressions.len() != expression.children.len() {
        None
    } else {
        Some(Expression::ArrayLiteral(expressions))
    }
}

fn visit_noise_expression<'a>(expression: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    let identifier: String = visit_identifier(expression.children.get(0).unwrap());
    // Has parameters
    let mut parameters: Vec<Expression> = Vec::new();
    if expression.children.len() > 3 {
        for child in &expression.children[2..expression.children.len() - 1] {
            parameters.push(visit_expression(child, context)?);
        }
    }
    let (density_function_ref, scaling) = context.declared_noise.get(&identifier).unwrap();
    let variable: Variable = Variable { name: Anonymous, t: VariableType::DensityInput };
    let variable_ref: Var = Var::new(context.arena.alloc(variable));
    let density_input: DensityInput = DensityInput {
        var: variable_ref,
        density_function: density_function_ref.clone(),
        scaled_origin: scaling.scaled_origin,
        scaled_position: scaling.scaled_position,
        dimensions: context.dimensions,
    };
    context.density_input_stack.push(density_input.clone());

    Some(Expression::DensityVariable(
        density_input,
        None,
    ))
}
fn visit_call_expression<'a>(expression: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    let identifier: String = visit_identifier(expression.children.get(0).unwrap());

    let mut arguments: Vec<Expression> = Vec::new();

    for (i, child) in expression.children[1..].iter().enumerate() {
        match visit_argument(child, context) {
            Some(argument) => arguments.push(argument),
            None => {
                context.errors.push(CompilationError::new(
                    format!(
                        "Failed to generate argument {} for function '{}'.\n\
                         Argument AST:\n{:#?}",
                        i,
                        identifier,
                        child,
                    )
                        .as_str(),
                    "visit_argument returned None.",
                ));
                return None;
            }
        }
    }

    let expected_number_of_arguments = expression.children.len() - 1;

    if arguments.len() != expected_number_of_arguments {
        context.errors.push(CompilationError::new(
            format!(
                "Invalid number of function arguments.\n\
                 Function: {}\n\
                 Expected: {}\n\
                 Actual: {}\n\
                 Call AST:\n{:#?}",
                identifier,
                expected_number_of_arguments,
                arguments.len(),
                expression,
            )
                .as_str(),
            "Inspect the AST to see what went wrong.",
        ));
        return None;
    }
    if let Some(function_ref) = context.functions.get(&identifier) {
        context.functions_stack.push(function_ref.clone());
        return Some(Expression::FunctionCall {
            function: *function_ref,
            parameters: arguments,
        });
    }
    if let Some(density_function_ref) = context.density_functions.get(&identifier) {
        let density_input: DensityInput = DensityInput {
            var: Var::new(
                context.arena.alloc(Variable {
                    name: Anonymous,
                    t: VariableType::DensityInput,
                })
            ),
            density_function: density_function_ref.clone(),
            scaled_origin: (1.0, 1.0, 1.0),
            scaled_position: (1.0, 1.0, 1.0),
            dimensions: context.dimensions,
        };
        context.density_input_stack.push(density_input.clone());
        return Some(Expression::DensityVariable(
            density_input,
            None,
        ));
    }
    context.errors.push(CompilationError::new(
        format!("Function '{}' not found.\n\
         Available functions: {:?}\n\
         Call AST:\n{}",
                identifier,
                context.functions.keys().collect::<Vec<_>>(),
                expression,
        )
            .as_str(),
        "The function was not registered in the current compilation context.", ));

    None
}


///
fn visit_binary_expression<'a>(expression: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    if let Some(term) = visit_term(expression.children.get(0).unwrap(), context) {
        if expression.children.len() > 1 {
            let op: BinaryOperator = visit_binary_operator(expression.children.get(1).unwrap(), context);
            if let AST::Node(node) = expression.children.get(2).unwrap() {
                let binary_expression: Expression = visit_binary_expression(node, context)?;

                Some(Expression::BinaryOp {
                    op,
                    left: Box::from(term),
                    right: Box::from(binary_expression),
                })
            } else {
                context.errors.push(CompilationError::new(
                    "Illegal body in binary expression.",
                    "Inspect the AST to see what went wrong.",
                ));
                None
            }
        } else {
            Some(term)
        }
    } else {
        None
    }
}
fn visit_binary_operator<'a>(ast: &AST, context: &mut Context<'a>) -> BinaryOperator {
    match ast {
        AST::Leaf(operator) => {
            if let TokenKind::Operator(op_name) = &operator.kind {
                match op_name.as_str() {
                    PLUS => BinaryOperator::Add,
                    MINUS => BinaryOperator::Subtract,
                    MULTI => BinaryOperator::Multiply,
                    DIV => BinaryOperator::Divide,
                    EQ => BinaryOperator::Equal,
                    NEQ => BinaryOperator::NotEqual,
                    LT => BinaryOperator::Less,
                    LEQ => BinaryOperator::LessEqual,
                    GT => BinaryOperator::Greater,
                    GEQ => BinaryOperator::GreaterEqual,
                    AND => BinaryOperator::And,
                    OR => BinaryOperator::Or,
                    _ => panic!("[GENERATION ERROR] Unknown binary operator: {}", op_name)
                }
            } else {
                panic!("[GENERATION ERROR] TokenKind for operator.")
            }
        }
        AST::Node(node) => {
            panic!("[GENERATION ERROR] Binary operator is a node, not a leaf.")
        }
    }
}

fn visit_unary_expression<'a>(expression: &Node, context: &mut Context<'a>) -> Option<Expression<'a>> {
    let unary_operator: UnaryOperator = visit_unary_operator(expression.children.get(0).unwrap(), context);
    let expression: Expression = visit_expression(expression.children.get(1).unwrap(), context)?;
    Some(Expression::UnaryOp {
        op: unary_operator,
        operand: Box::from(expression),
    })
}

fn visit_unary_operator<'a>(ast: &AST, context: &mut Context<'a>) -> UnaryOperator {
    match ast {
        AST::Leaf(token) => {
            if let TokenKind::Operator(op) = &token.kind {
                match op.as_str() {
                    NOT => UnaryOperator::Negate,
                    MINUS => UnaryOperator::Negate,
                    _ => panic!("[GENERATION ERROR] Unknown unary operator: {}", token)
                }
            } else {
                panic!("[GENERATION ERROR] Wrong AST expression.")
            }
        }
        _ => panic!("[GENERATION ERROR] Wrong AST expression."),
    }
}


/// ==================================================================
///                            AUXILIARIES
/// ==================================================================
fn visit_identifier(statement: &AST) -> String {
    if let AST::Leaf(leaf) = statement {
        if let TokenKind::Identifier(identifier) = &leaf.kind {
            identifier.clone()
        } else {
            panic!("[GENERATION ERROR] First node of declare statement is not an identifier.")
        }
    } else {
        panic!("[Generation ERROR] Identifier is not a leaf:{}", statement)
    }
}

///
fn visit_type(types: &AST) -> VariableType {
    match types {
        AST::Leaf(token) => {
            if let TokenKind::Type(str) = &token.kind {
                match str.as_str() {
                    DENSITY => { VariableType::DensityInput }
                    PERM => { VariableType::PermutationTable }
                    VEC => { VariableType::Vec3 }
                    POS => { VariableType::Pos3 }
                    INT => { VariableType::I32 }
                    FLOAT => { VariableType::F32 }
                    LONG => { VariableType::I64 }
                    _ => { panic!("[GENERATION ERROR] Unknown Type") }
                }
            } else {
                panic!("[GENERATION ERROR] Unknown TokenKind for Type")
            }
        }
        AST::Node(_) => {
            panic!("[GENERATION ERROR] Type cannot be a node.")
        }
    }
}
fn visit_parameter<'a>(statement: &Node, context: &mut Context<'a>) -> Option<Var<'a>> {
    let identifier: String = visit_identifier(statement.children.get(0)?);
    let variable_type: VariableType = visit_type(statement.children.get(1)?);
    let variable = context.arena.alloc(Variable {
        name: Prefixed(identifier),
        t: variable_type,
    });
    Some(Var::new(variable))
}
fn visit_argument<'a>(statement: &AST, context: &mut Context<'a>) -> Option<Expression<'a>> {
    match statement {
        AST::Leaf(token) => {
            match &token.kind {
                TokenKind::Identifier(identifier) => {
                    if let Some(variable) = context.declared_variables.get(identifier) {
                        Some(Expression::Variable(variable.clone()))
                    } else {
                        let error: CompilationError = CompilationError::new(
                            format!("Attempted usage of undeclared identifier: {}", identifier).as_str(),
                            format!("Consider defining \"{}\".", identifier).as_str(),
                        );
                        context.errors.push(error);
                        None
                    }
                }
                _ => {
                    let error: CompilationError = CompilationError::new(
                        format!("Incorrect token type found as an argument: {}", token).as_str(),
                        "Check the AST and grammar to identify what is wrong.",
                    );
                    context.errors.push(error);
                    None
                }
            }
        }
        AST::Node(node) => {
            if node.children.len() != 1 {
                context.errors.push(CompilationError::new(
                    "More than one child in an argument expression, which should be impossible",
                    "Inspect the AST.",
                ));
                None
            } else {
                visit_expression(node.children.get(0).unwrap(), context)
            }
        }
    }
}

fn visit_term<'a>(term: &AST, context: &mut Context<'a>) -> Option<Expression<'a>> {
    match term {
        AST::Leaf(leaf) => {
            match &leaf.kind {
                TokenKind::Literal(number) => {
                    if is_float(number) {
                        Some(Expression::Double(number.as_str().parse::<f64>().unwrap()))
                    } else {
                        Some(Expression::Int(number.as_str().parse::<i32>().unwrap()))
                    }
                }
                TokenKind::Identifier(identifier) => {
                    //todo: fix using symbol table
                    if let Some(variable) = context.declared_variables.get(identifier) {
                        Some(Expression::Variable(variable.clone()))
                    } else {
                        panic!("[GENERATION ERROR] Variable declared undefined identifier :{}", identifier)
                    }
                }
                _ => panic!("[GENERATION ERROR] First node of term is not a literal.")
            }
        }
        AST::Node(node) => {
            panic!("[GENERATION ERROR] Term cannot be a node!")
        }
    }
}
const DOUBLE_PERLIN_NOISE_AMPLITUDE: f64 = 0.16666666666666666;
const DOUBLE_PERLIN_OFFSET: f64 = 1.0181268882175227;

pub fn lower_normal_noise<'m>(
    arena: &'m bumpalo::Bump,
    noise: NormalNoise,
    permutation_name: &str,
    cname: String,
    origin_scale: (f64, f64, f64),
    position_scale: (f64, f64, f64),
    as_density: bool,
) -> (Function<'m>, Vec<PermutationTableInput>) {
    let mut variables = Vec::new();
    let mut body = Vec::new();

    // create a random number seed generator

    /* -----------------------------
    Input position
    ----------------------------- */
    let rpos3 = newvar(arena, "rpos3", VariableType::Vec3);
    if as_density {
        let origin = newvar(arena, "origin", VariableType::Vec3);
        let pos3 = newvar(arena, "pos3", VariableType::Pos3);
        variables.push(rpos3.clone());
        body.push(Statement::Assign {
            target: rpos3.clone(),
            value: make_rpos3(pos3.clone(), origin.clone(), origin_scale, position_scale),
        });
    }

    // create perlin rpos3fxs for each octave
    // let rpos3f0 = rpos3 * freq0
    let frequencies = filtered_frequency_amplitude_list(noise);
    let mut rpos3fxs = Vec::new();
    for (i, (freq, _, _)) in frequencies.iter().enumerate() {
        let rpos3f = newvar(arena, &format!("rpos3f{}", i), VariableType::Vec3);
        body.push(Statement::Assign {
            target: rpos3f.clone(),
            value: Expression::BinaryOp {
                op: BinaryOperator::Multiply,
                left: Box::new(Expression::Variable(rpos3.clone())),
                right: Box::new(Expression::Double(*freq)),
            },
        });
        rpos3fxs.push(rpos3f.clone());
        variables.push(rpos3f);
    }

    // call perlin for each octave, and additionally add another perlin call with the same frequency but offset position
    // n[i] = (perlin(rpos3fi) + perlin(rpos3fi * scaling)) * amp[i]
    let normal_amplitude = double_perlin_amplitude(noise);
    let mut noise_terms = Vec::new();
    let mut permutation_table_inputs = Vec::new();
    for (i, (_, amp, octave_id)) in frequencies.iter().enumerate() {
        let n = newvar(arena, &format!("n{}", octave_id), VariableType::F32);

        // let noise_ident = random::xoroshiro_seed(&cname);
        // let perlin_ident = random::xoroshiro_seed(&format!("octave_{}", octave_id));
        let perm1 = PermutationTableInput::PerlinNoise {
            ident: permutation_name.to_string(),
            subident: Some(format!("octave_{}", octave_id)),
            subident_index: 0,
        };
        let perm2 = PermutationTableInput::PerlinNoise {
            ident: permutation_name.to_string(),
            subident: Some(format!("octave_{}", octave_id)),
            subident_index: 1,
        };
        let perm1_var = Expression::PermutationTable(perm1.clone());
        let perm2_var = Expression::PermutationTable(perm2.clone());
        permutation_table_inputs.push(perm1);
        permutation_table_inputs.push(perm2);
        let perlin1 = Expression::ExternCall {
            function_name: "perlin".into(),
            parameters: vec![Expression::Variable(rpos3fxs[i].clone()), perm1_var],
            parameter_types: vec![VariableType::Vec3, VariableType::PermutationTable],
        };
        let scaled_rpos3f = Expression::BinaryOp {
            op: BinaryOperator::Multiply,
            left: Box::new(Expression::Variable(rpos3fxs[i].clone())),
            right: Box::new(Expression::Double(DOUBLE_PERLIN_OFFSET)),
        };
        let perlin2 = Expression::ExternCall {
            function_name: "perlin".into(),
            parameters: vec![scaled_rpos3f, perm2_var],
            parameter_types: vec![VariableType::Vec3, VariableType::PermutationTable],
        };
        let noise_sum = Expression::BinaryOp {
            op: BinaryOperator::Add,
            left: Box::new(perlin1),
            right: Box::new(perlin2),
        };
        let scaled_noise = Expression::BinaryOp {
            op: BinaryOperator::Multiply,
            left: Box::new(noise_sum),
            right: Box::new(Expression::Double(*amp)),
        };
        body.push(Statement::Assign {
            target: n.clone(),
            value: scaled_noise,
        });
        noise_terms.push(Expression::Variable(n.clone()));
        variables.push(n);
    }

    // sum all noise terms
    let sum = noise_terms
        .into_iter()
        .reduce(|a, b| Expression::BinaryOp {
            op: BinaryOperator::Add,
            left: Box::new(a),
            right: Box::new(b),
        })
        .unwrap();

    let final_sum = Expression::BinaryOp {
        op: BinaryOperator::Multiply,
        left: Box::new(sum),
        right: Box::new(Expression::Double(normal_amplitude)),
    };
    body.push(Statement::Return(final_sum));
    let return_type: VariableType = VariableType::F64;
    (
        Function {
            canonical_name: Some(cname),
            //density_inputs: vec![],
            //helper_functions: vec![],
            parameters: vec![rpos3],
            body,
            variables,
            return_type,
        },
        permutation_table_inputs,
    )
}

fn filtered_frequency_amplitude_list(noise: NormalNoise) -> Vec<(f64, f64, i32)> {
    // get the base frequency from the first octave
    let mut freqs = Vec::new();
    let mut freq = 2.0f64.powi(noise.first_octave);
    let mut persistence = calc_persistence(noise.amplitudes.len() as i32);
    for i in 0..noise.amplitudes.len() {
        // if the amplitude for this octave is 0, skip it
        if noise.amplitudes[i] != 0.0 {
            let l = noise.first_octave + i as i32;
            freqs.push((freq, noise.amplitudes[i] * persistence, l));
        }
        freq *= 2.0;
        persistence /= 2.0;
    }
    freqs
}

/*
private DoublePerlinNoiseSampler(Random random, DoublePerlinNoiseSampler.NoiseParameters parameters, boolean modern) {
        int i = parameters.firstOctave;
        DoubleList doubleList = parameters.amplitudes;
        this.parameters = parameters;
        if (modern) {
            this.firstSampler = OctavePerlinNoiseSampler.create(random, i, doubleList);
            this.secondSampler = OctavePerlinNoiseSampler.create(random, i, doubleList);
        } else {
            this.firstSampler = OctavePerlinNoiseSampler.createLegacy(random, i, doubleList);
            this.secondSampler = OctavePerlinNoiseSampler.createLegacy(random, i, doubleList);
        }

        int j = Integer.MAX_VALUE;
        int k = Integer.MIN_VALUE;
        DoubleListIterator doubleListIterator = doubleList.iterator();

        while (doubleListIterator.hasNext()) {
            int l = doubleListIterator.nextIndex();
            double d = doubleListIterator.nextDouble();
            if (d != 0.0) {
                j = Math.min(j, l);
                k = Math.max(k, l);
            }
        }

        this.amplitude = 0.16666666666666666 / createAmplitude(k - j);
        this.maxValue = (this.firstSampler.getMaxValue() + this.secondSampler.getMaxValue()) * this.amplitude;
    }
*/

fn double_perlin_amplitude(noise: NormalNoise) -> f64 {
    let (min_octave, max_octave) = calc_octave_range(noise);
    DOUBLE_PERLIN_NOISE_AMPLITUDE / create_amplitude(max_octave - min_octave)
}

/*
private static double createAmplitude(int octaves) {
        return 0.1 * (1.0 + 1.0 / (octaves + 1));
    }
     */

fn calc_octave_range(noise: NormalNoise) -> (i32, i32) {
    let mut min_octave = i32::MAX;
    let mut max_octave = i32::MIN;

    for (i, amp) in noise.amplitudes.iter().enumerate() {
        if *amp != 0.0 {
            min_octave = min_octave.min(i as i32);
            max_octave = max_octave.max(i as i32);
        }
    }

    (min_octave, max_octave)
}

fn create_amplitude(octaves: i32) -> f64 {
    0.1 * (1.0 + 1.0 / ((octaves as f64) + 1.0))
}

// Math.pow(2.0, i - 1) / (Math.pow(2.0, i) - 1.0)

fn calc_persistence(amplitudes_count: i32) -> f64 {
    (2.0f64.powi(amplitudes_count - 1)) / (2.0f64.powi(amplitudes_count) - 1.0)
}