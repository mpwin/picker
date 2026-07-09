use std::env;
use std::path::Path;

fn main() {
    let args = env::args().collect::<Vec<String>>();
    let path = Path::new(args.get(1).expect("path argument is required"));

    let leaves = picker::gather_leaves(&path);
    println!("Uniform Pick | {} Leaves", leaves.len());

    let pick = picker::pick(&leaves);
    println!("{pick}");
}
