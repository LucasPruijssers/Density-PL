# The Density Programming Language

This repository contains source code for the Density Programming Language.

## What is Density?

Density is a domain specific language that facilitates procedural terrain generation on both CPU/GPU targets.
It builds on top of the SPMT (Single Program Multiple Target) model, which enables a single program to compile
to both CPU and GPU targets.

SPMT requires that code is structured as a Directed Acyclic Graph (DAG). This structure is enforced in Density
by forbidding forward referencing. Therefore, any code calling other functions requires that
the called function has been defined beforehand.

Programmers can define noise and density functions to implement their procedural terrain generation.

The programmer can define noise in a "Noise block". Each noise definition requires a noise strategy, an identifier,
and arguments. An example is provided below:

```
noise {
// DoubleOctavePerlin takes amplitudes and an octave argument
Erosion<DoubleOctavePerlin>([1, 1, 1, 1], - 5);
Gravel<DoubleOctavePerlin>([1, 1, 1, 0, 1], - 1);
}
```

Density does not include access modifiers. The security benefits that access modifiers offer does not benefit Density,
since it is only intended for programming density and noise functions. Consequently, noise functions that are defined
in a noise block are simply defined from that point onward. This also means that the above code is synonymous to the
example below, assuming no new code is defined in between noise blocks. Noise cannot have an empty body.

```
noise {
Erosion<DoubleOctavePerlin>([1, 1, 1, 1], - 5);
}

noise {
Gravel<DoubleOctavePerlin>([1, 1, 1, 0, 1], - 1);
}
```

Noise strategies can be defined by the programmer, though Density offers basic noise utilities the programmer can
utilize. Strategies are essentially function crafters.

Once a noise function has been defined it can be freely used in (density) functions:

```
// Assume we defined Erosion and Gravel

density land() {
    return Erosion<base_position>;
}
```

## Repository Structure

The repository contains a "compiler" folder which contains all compiler-related files. The "programs" folder contains
some programs.
The compiler is invoked by the main function in the main.rs file.

- compiler.rs: Compilation entry-point for Density programs
- constants.rs: Contains constants used throuhout the compiler
- generator.rs: Contains AST visitors for code generation
- grammar.rs: Contains grammar rules for Density's grammar
- lexer.rs: Contains tokenizers for Density programs
- optimizer.rs: Contains pre- and post-processing functions
- parser.rs: Contains parsing functions. The parser is data-driven based on grammar.rs, so the parser does not change
  when grammar rules change.

The repository is dependent on the 'tungsten-wg' crate. At the time of writing, this is a repository I manually have to read from disk, though it will be uploaded to crates.io in the future.

## Known bugs

This compiler is not yet finished and there are some known issues:

- The SPMT IR is still in development. As of writing (28/06/2026), the crate that provides SPMT results in code that is
  incompatible with the benchmarking tool and Tungsten. For the paper I wrote, I used an older version which was
  compatible.
- Binary expressions fail to evaluate function calls inlined. Therefore, (density,noise) function calls should be
  assigned to a variable. This variable can be freely used in calculation. I suspect a grammar rule is at fault.
- Variable declaration always need assignment.
- Circular dependencies are not prevented between imports, i.e. if two files import each other, this will fail.
- There is currently no scoping, meaning a function that is declared in one function body can be used elsewhere.
- Type checking is not done in Density, rather in SPMT. Essentially, code with incorrect types will fail as
  SPMT code, instead of failing during the compilation process. This is bad practice, and will be changed in the future.
- Only three-dimensional tuples are supported as opposed to arbitrary length tuples.

## Grammar Specification

Below is Density's Grammar.

This specification is outdated, since the grammar was iteratively changed over the course of building this compiler.
For accurate grammar rules, please see the grammar rules in "compiler/grammar.rs".
The grammar is simply a map, so by printing it you'll see all grammar rules.

```
Program -> StatementList


Type -> 
| Array
| FLOAT
| INT
| LONG
| POS
| VEC
| PERM
| DENSE 

Array -> L_SQUARE Type R_SQUARE

ParameterList ->
| Parameter COMMA ParameterList
| Parameter
Parameter -> 
| Identifier COLON Type
| EMPTY
ArgumentList -> 
| Argument COMMA ArgumentList 
| Argument
| EMPTY

Argument ->
| Expression
| Identifier
| Empty

StatementList ->
| Statement StatementList
| EMPTY


Statement ->
| ImportStat  
| MainStat
| DensityStat
| StrategyStat
| NoiseStat
| FunctionStat
| DeclareStat
| IfStat
| WhileStat
| ReturnStat


ImportStat -> IMPORT IDENTIFIER FILE_EXTENSION EOL
MainStat -> FN MAIN L_BRACE Parameter R_BRACE BlockExpression
DensityStat -> DENSITY IDENTIFIER L_BRACE ParameterList R_BRACE BlockExpression
FunctionStat -> FN IDENTIFIER L_BRACE ParameterList R_BRACE BlockExpression
DeclareStat -> LET IDENTIFIER COLON Type ASSIGN Expression EOL
IfStat ->
| IF Expression BlockExpression ElseStat
| IF Expression BlockExpression
ElseStat -> 
| ELSE BlockExpression
WhileStat -> WHILE BoolExpression BlockExpression
ReturnStat -> RETURN EXPRESSION EOL

StrategyStat -> STRATEGY IDENTIFIER L_BRACE ParameterList R_BRACE BlockExpression

NoiseStat ->  NOISE L_CURLY NoiseBlock R_CURLY

NoiseBlock -> 
| NoiseDeclare NoiseBlock
| Empty

NoiseDeclare -> IDENTIFIER LT IDENTIFIER GT L_BRACE ArgumentList R_BRACE EOL


Expression ->
| BlockExpression
| VecExpression
| ArrayExpression
| NoiseExpression
| CallExpression
| BinaryExpression
| UnaryExpression
| Term
 

BlockExpression -> L_CURLY StatementList R_CURLY
VecExpression ->
| VecDeclare
| VecAccess
ArrayExpression ->
| ArrayDeclare
| ArrayAccess
CallExpression -> 
| IDENTIFIER L_BRACE ArgumentList R_BRACE 
| IDENTIFIER L_BRACE  R_BRACE 
BinaryExpression ->
| Term BinaryOperator BinaryExpression
| Term 
UnaryExpression -> UnaryOperator Expression

VecDeclare -> L_BRACE TERM COMMA TERM COMMA TERM R_BRACE
VecAccess ->
| IDENTIFIER PERIOD ZERO
| IDENTIFIER PERIOD ONE
| IDENTIFIER PERIOD TWO 

ArrayDeclare -> L_SQUARE ArrayArguments R_SQUARE
ArrayArguments -> 
| BinaryExpression COMMA ArrayArguments
| BinaryExpression
| Empty
ArrayAccess -> Identifier L_SQUARE BinaryExpression R_SQUARE

NoiseExpression -> IDENTIFIER LT ArrayArguments GT

BinaryOperator ->
| PLUS
| MINUS
| MULT
| DIV
| MOD
| EQ
| NEQ
| LT
| GT
| GEQ
| AND
| OR 


UnaryOperator ->
| MINUS
| NOT


Term ->
| IDENTIFIER
| NUMBER
| TRUE
| FALSE


LET -> “let”
FN -> “fn”
MAIN -> “main”
DENSITY -> “density”
NOISE -> “noise”
STRATEGY -> "strategy" 
IF -> “if”
FOR -> “for”
ELSE -> “else”
WHILE -> “while”
BREAK -> “break”
RETURN -> “return”

FLOAT -> "f32"
INT -> "i32"
LONG -> "i64"
POS -> "pos3" // Three vector of integers
VEC -> "vec3" // Three vector of floats
PERM -> "perm"
DENSE -> "dense"
FILE_EXTENSION -> ".dsy"

ZERO -> "0"
ONE -> "1"
TWO -> "2"
L_BRACE -> “(“
R_BRACE -> “)“
L_CURLY -> “{“
R_CURLY -> “}”
L_SQUARE -> "["
R_SQUARE -> "]"
L_POINTY -> "<"
R_POINTY -> ">" 
ASSIGN -> “=”
EQ -> “==”
NEQ -> “!=”
LT -> “ <”
LEQ -> “<=”
GT -> “>”
GEQ -> “>=”
AND -> “&&”
OR -> “||”
NOT -> “!”
TRUE -> “true”
FALSE -> “false”
PLUS -> “+”
MINUS -> “-”
MULT -> “*”
DIV -> “/”
MOD -> "%"
COMMA -> ","
COLON -> ":"
PERIOD -> "."
EOL -> “;”
EMPTY -> ""
```