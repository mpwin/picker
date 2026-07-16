mod gather;
mod leaf;
mod pick;
mod tree;

use std::env;
use std::path::Path;

fn main() {
    let args = env::args().collect::<Vec<String>>();
    let path = Path::new(args.get(1).expect("path argument is required"));

    let tree = tree::Tree::build(path);
    let _tree_leaves = tree.leaves();

    let leaves = gather::gather_leaves(&path);
    println!("Uniform Pick | {} Leaves", leaves.len());

    if let Some(pick) = pick::pick(&leaves) {
        println!("{pick}");
    }
}
