pub const LET: &str = "let";
pub const FN: &str = "fn";
pub const IMPORT: &str = "import";
pub const MAIN: &str = "Main";
pub const DENSITY: &str = "Density";
pub const NOISE: &str = "Noise";
pub const IF: &str = "if";
pub const ELSE: &str = "else";
pub const FOR: &str = "for";
pub const WHILE: &str = "while";
pub const BREAK: &str = "break";
pub const RETURN: &str = "return";
pub const FLOAT: &str = "f32";
pub const INT: &str = "i32";
pub const LONG: &str = "i64";
pub const POS: &str = "Pos3";
pub const VEC: &str = "Vec3";
pub const PERM: &str = "Perm";
pub const DENSE: &str = "Dense";
pub const L_BRACE: &str = "(";
pub const R_BRACE: &str = ")";
pub const L_CURLY: &str = "{";
pub const R_CURLY: &str = "}";
pub const L_SQUARE: &str = "[";
pub const R_SQUARE: &str = "]";
pub const ASSIGN: &str = "=";
pub const STRATEGY: &str = "Strategy";
pub const EQ: &str = "==";
pub const NEQ: &str = "!=";
pub const LT: &str = "<";
pub const GT: &str = ">";
pub const LEQ: &str = "<=";
pub const GEQ: &str = ">=";
pub const AND: &str = "&&";
pub const OR: &str = "||";
pub const NOT: &str = "!";
pub const TRUE: &str = "true";
pub const FALSE: &str = "false";
pub const PLUS: &str = "+";
pub const MINUS: &str = "-";
pub const MULTI: &str = "*";
pub const DIV: &str = "/";
pub const MOD: &str = "%";
pub const COLON: &str = ":";
pub const EOL: &str = ";";
pub const COMMA: &str = ",";
pub const PERIOD: &str = ".";
pub const EMPTY: &str = "";

// ===============================
//         GRAMMAR CONSTANTS
// ===============================
pub const PROGRAM: &str = "PROGRAM";
pub const STATEMENT: &str = "STATEMENT";
pub const PARAMETER: &str = "PARAMETER";
pub const ARGUMENT: &str = "ARGUMENT";
pub const ARGUMENT_LIST: &str = "ARGUMENT_LIST";
pub const PARAMETER_LIST: &str = "PARAMETER_LIST";
pub const IDENTIFIER: &str = "IDENTIFIER";
pub const IMPORT_STATEMENT: &str = "IMPORT_STATEMENT";
pub const MAIN_STATEMENT: &str = "MAIN_STATEMENT";
pub const DENSITY_STATEMENT: &str = "DENSITY_STATEMENT";
pub const NOISE_STATEMENT: &str = "NOISE_STATEMENT";

pub const FUNCTION_STATEMENT: &str = "FUNCTION_STATEMENT";
pub const DECLARE_STATEMENT: &str = "DECLARE_STATEMENT";
pub const NOISE_BLOCK: &str = "NOISE_BLOCK";
pub const NOISE_DECLARE: &str = "NOISE_DECLARE";
pub const IF_STATEMENT: &str = "IF_STATEMENT";
pub const ELSE_STATEMENT: &str = "ELSE_STATEMENT";
pub const WHILE_STATEMENT: &str = "WHILE_STATEMENT";
pub const RETURN_STATEMENT: &str = "RETURN_STATEMENT";
pub const STATEMENT_LIST: &str = "STATEMENT_LIST";
pub const EXPRESSION: &str = "EXPRESSION";
pub const BLOCK_EXPRESSION: &str = "BLOCK_EXPRESSION";
pub const BINARY_EXPRESSION: &str = "BINARY_EXPRESSION";
pub const BINARY_OPERATOR: &str = "BINARY_OPERATOR";
pub const UNARY_EXPRESSION: &str = "UNARY_EXPRESSION";
pub const UNARY_OPERATOR: &str = "UNARY_OPERATOR";
pub const ARRAY_EXPRESSION: &str = "ARRAY_EXPRESSION";
pub const ARRAY_DECLARE: &str = "ARRAY_DECLARE";
pub const ARRAY_ACCESS: &str = "ARRAY_ACCESS";
pub const ARRAY_ARGUMENTS: &str = "ARRAY_ARGUMENTS";
pub const STRATEGY_STATEMENT: &str = "STRATEGY_STATEMENT";
pub const CALL_EXPRESSION: &str = "CALL_EXPRESSION";
pub const VEC_EXPRESSION: &str = "VEC_EXPRESSION";
pub const VEC_DECLARE: &str = "VEC_DECLARE";
pub const VEC_ACCESS: &str = "VEC_ACCESS";
pub const FILE_EXTENSION: &str = "dsy";
pub const NOISE_EXPRESSION: &str = "NOISE_EXPRESSION";
pub const NUMBER_OF_DENSITY_ARGUMENTS: usize = 4;
pub const ZERO: &str = "0";
pub const ONE: &str = "1";
pub const TWO: &str = "2";
pub const HASHTAG: &str = "#";
pub const TERM: &str = "TERM";
pub const ARRAY: &str = "ARRAY";
pub const TYPE: &str = "TYPE";
pub const NUMBER: &str = "NUMBER";
pub const BASE_FILE_PATH_STRING: &str = "src/programs/";
pub const FINAL_DENSITY: &str = "final_density"; // a hardcode SPMT string to indicate entrypoint
pub const KEYWORDS: &[&str] = &[
    IMPORT,
    MAIN,
    DENSITY,
    NOISE,
    FN,
    LET,
    IF,
    ELSE,
    FOR,
    WHILE,
    BREAK,
    RETURN,
    STRATEGY,
    FILE_EXTENSION,
];

pub const PUNCTUATIONS: &[&str] = &[
    EOL,
    L_BRACE,
    R_BRACE,
    L_CURLY,
    R_CURLY,
    L_SQUARE,
    R_SQUARE,
    COMMA,
    PERIOD,
    COLON,
    HASHTAG
];
pub const OPERATORS: &[&str] = &[
    PLUS,
    MINUS,
    MULTI,
    ASSIGN,
    EQ,
    LT,
    LEQ,
    GT,
    GEQ,
    NEQ,
    DIV,
    AND,
    OR
];
pub const TYPES: &[&str] = &[
    INT,
    FLOAT,
    LONG,
    POS,
    VEC,
    PERM,
    DENSE,
];
