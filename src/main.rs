use std::env;
use std::path::Path;

use rand::seq::IndexedRandom;

fn main() {
    let args = env::args().collect::<Vec<String>>();
    let path = Path::new(args.get(1).expect("path argument is required"));

    let mut leaves: Vec<picker::Leaf> = Vec::new();
    let mut steps: Vec<picker::Step> = Vec::new();
    picker::walk(path, &mut leaves, &mut steps);
    println!("Uniform Pick | {} Leaves", leaves.len());

    let pick = leaves.choose(&mut rand::rng()).unwrap();
    println!("{pick}");
}
