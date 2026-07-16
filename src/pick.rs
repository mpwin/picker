use rand::seq::IndexedRandom;

use crate::tree::Tree;

pub fn uniform(tree: &Tree) {
    let mut rng = rand::rng();
    let leaves = tree.leaves();
    println!("Uniform Pick | {} Leaves", leaves.len());

    let pick = leaves.choose(&mut rng).unwrap();
    println!("{}", pick);
}
