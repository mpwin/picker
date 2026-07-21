mod pick;
mod tree;

use std::env;
use std::path::Path;

use tree::Tree;

fn main() {
    let args = env::args().collect::<Vec<String>>();
    let path = Path::new(args.get(1).expect("path argument is required"));

    let tree = Tree::build(path);

    if args.iter().any(|arg| arg == "-h") {
        pick::hierarchical(&tree);
    } else {
        pick::uniform(&tree);
    }
}
