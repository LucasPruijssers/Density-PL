mod compiler;
use tungsten_wg::*;
use crate::compiler::compiler::Context;
use crate::spmt::model::{Name, Var, Variable, VariableType, SPMT};
use bumpalo::Bump;
use clap::Parser;
use std::{collections::HashMap, path::{Path, PathBuf}};


use crate::spmt::pretty::Printer;
use crate::{
    rcl::codegen::RustCodeGenerator,
    spmt::{
        dag::DensityDAG,
        model::Addr,
        pretty::PrettyPrint,
    },
    transform_orchestration_gpu::GpuOrchestrationCodegen,
    transform_orchestration_rcl::OrchestrationConverter,
};


#[derive(Parser, Debug)]
#[command(version, about = "Density Programming Language Compiler", long_about = None)]
struct Args {
    /// File path to program
    #[arg(short, long, default_value = "src/programs/mountains.dsy")]
    path: String,

    /// Output directory for generated code and shaders
    #[arg(short, long, default_value = "../Tungsten/libtungsten")]
    output_dir: PathBuf,

    /// Whether to skip WGSL shader generation
    #[arg(long, default_value_t = true)]
    skip_shaders: bool,

    // chunks per batch
    /// Chunk size for generation (e.g., 16 for 16x16 chunks, 32 for 32x32, etc.)
    /// Only useful for benchmarking for now
    /// Maximum is 128 for cross compatibility on GPUs
    #[arg(long, default_value_t = 16)]
    chunk_size: usize,

    /// Whether to output intermediate representations to files
    #[arg(long, default_value_t = false)]
    emit_intermediates: bool,

    /// Enable verbose logging of arena usage
    #[arg(short, long)]
    verbose: bool,
}

/// Compiles a program with supplied file path.
/// Cargo compiles from the root.
/// 'cargo run -- --path <file path>'
fn main() {
    let args: Args = Args::parse();
    let path: &Path = Path::new(args.path.as_str());
    let arena = Bump::new();
    let world_height: i32 = 2096; // 2096 for JJThunder, 384 for Vanilla


    let mut context: Context = compiler::compiler::get_context(&arena, (16, world_height, 16));
    compiler::compiler::compile(path, &mut context);
    let spmt: SPMT = SPMT {
        density_functions: context.density_functions.values().cloned().collect(),
        functions: context.functions.values().cloned().collect(),
        main_density_functions: context.main_density_functions.values().cloned().collect(),
    };
    let mut printer = Printer::new();

    spmt.pretty(&mut printer);

    let output = printer.finish();

    println!("{}", output);
}

