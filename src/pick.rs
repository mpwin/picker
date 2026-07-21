use rand::{
    seq::IndexedRandom,
    RngExt,
};

use crate::tree::Tree;

pub fn hierarchical(tree: &Tree) {
    let mut rng = rand::rng();
    println!("Hierarchical Pick");

    let pick = tree.descend(|len| rng.random_range(0..len)).unwrap();
    println!("{}", pick);
}

pub fn uniform(tree: &Tree) {
    let mut rng = rand::rng();
    let leaves = tree.leaves();
    println!("Uniform Pick | {} Leaves", leaves.len());

    let pick = leaves.choose(&mut rng).unwrap();
    println!("{}", pick);
}
