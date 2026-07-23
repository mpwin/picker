mod pick;
mod tree;

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

use tree::Tree;

#[derive(Parser)]
#[command(about = "Pick a random leaf from a tree of files.")]
struct Args {
    path: PathBuf,

    #[arg(short, long, default_value = "uniform")]
    mode: Mode,
}

#[derive(Clone, ValueEnum)]
enum Mode {
    Hierarchical,
    Uniform,
}

fn main() {
    let args = Args::parse();
    let tree = Tree::build(&args.path);

    match args.mode {
        Mode::Hierarchical => pick::hierarchical(&tree),
        Mode::Uniform => pick::uniform(&tree),
    }
}
