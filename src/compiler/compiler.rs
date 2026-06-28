use crate::compiler::generator::*;
use crate::compiler::lexer::*;
use crate::compiler::optimizer::*;
use crate::compiler::parser::*;
use crate::spmt::model::{DensityFunctionRef, DensityInput, FunctionRef, Name, Var, Variable, VariableType};
use bumpalo::Bump;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fmt::Display;
use std::fs;
use std::path::Path;

/// The dimensions and scaling of a noise declaration.
pub struct Scaling {
    pub scaled_origin: (f64, f64, f64),
    pub scaled_position: (f64, f64, f64),
}
impl Scaling {
    pub fn new(scaled_origin: (f64, f64, f64), scaled_position: (f64, f64, f64)) -> Self {
        Self {
            scaled_origin,
            scaled_position,
        }
    }
}

/// Compilation context
pub struct Context<'m> {
    pub arena: &'m Bump,
    pub declared_noise: HashMap<String, (DensityFunctionRef<'m>, Scaling)>,
    pub declared_imports: HashSet<String>,
    pub declared_variables: HashMap<String, Var<'m>>,

    pub compiling_function_name: Option<String>, // Name of the function that is currently being compiled
    pub variables_stack: Vec<String>, // Stack of variable identifiers
    pub functions_stack: Vec<FunctionRef<'m>>, // Stack of function pointers
    pub density_input_stack: Vec<DensityInput<'m>>, // Stack of density inputs

    // SPMT
    pub density_functions: HashMap<String, DensityFunctionRef<'m>>,
    pub functions: HashMap<String, FunctionRef<'m>>,
    pub main_density_functions: HashMap<String, (DensityFunctionRef<'m>, (i32, i32, i32))>,

    pub dimensions: (i32, i32, i32),
    pub errors: Vec<CompilationError>,

}
impl Display for Context<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Declared functions:")?;
        for function in &self.functions {
            writeln!(f, "{}", function.0)?;
        }
        writeln!(f, "Used imports:")?;
        for import in &self.declared_imports {
            writeln!(f, "{}", import)?;
        }
        Ok(())
    }
}
pub struct CompilationError {
    pub(crate) message: String,
    pub(crate) advice: String,
}

impl CompilationError {
    pub fn new(message: &str, advice: &str) -> Self {
        CompilationError {
            message: message.to_string(),
            advice: advice.to_string(),
        }
    }
}

impl Display for CompilationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[COMPILATION ERROR] {}\n Help: {}\n", self.message, self.advice)
    }
}

/// Initializes compilation context
pub fn get_context(arena: &'_ Bump, dimensions: (i32, i32, i32)) -> Context<'_> {
    Context {
        arena,
        declared_noise: HashMap::new(),
        declared_imports: HashSet::new(),
        declared_variables: HashMap::new(),

        compiling_function_name: None,
        variables_stack: Vec::new(),
        density_input_stack: Vec::new(),
        functions_stack: Vec::new(),

        density_functions: HashMap::new(),
        functions: HashMap::new(),
        main_density_functions: HashMap::new(),
        dimensions,
        errors: Vec::new(),
    }
}
/// Attempts to read a file using the supplied file path
fn read_file(file_path: &Path) -> String {
    let file_contents = fs::read_to_string(&file_path)
        .unwrap_or_else(|err| {
            panic!(
                "Failed to read file '{:#?}'. Error: {:#?}",
                file_path,
                err
            );
        });
    println!("Successfully read file '{:#?}'", file_path);
    println!("{}", file_contents);
    file_contents
}
fn add_initial_variables(context: &mut Context) {
    let variable = Variable {
        name: Name::Named("pos3".to_string()),
        t: VariableType::Pos3,
    };
    let variable_ref: Var = Var::new(context.arena.alloc(variable));
    context.declared_variables.insert("pos3".parse().unwrap(), variable_ref);
}
/// Density compilation entrypoint.
pub fn compile(file_path: &'_ Path, context: &mut Context) {
    // Read program file

    println!("Compiling {}", file_path.display());
    if let Ok(cwd) = env::current_dir() {
        println!("Current working directory: {}", cwd.display());
    }
    let file_contents: String = read_file(file_path);

    // Tokenize file contents
    let tokens: Vec<Token> = lex(&file_contents);
    println!("{:#?}", tokens);
    // Parse to Concrete Syntax Tree (CST)
    let cst: AST = parse_program(tokens);

    // Preprocess to Abstract Syntax Tree (AST)
    let ast: AST;
    match postprocess(&cst) {
        Some(res) => {
            ast = res;
            println!("Successfully parsed {:?}:\n{}", file_path, ast);
        }
        None => panic!("Failed to compile AST."),
    }

    add_initial_variables(context);
    generate_spmt(ast, context);
    if !&context.errors.is_empty() {
        for error in &context.errors {
            println!("{}", error);
        }
        panic!()
    }
}