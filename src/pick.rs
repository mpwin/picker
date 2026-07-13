use rand::seq::IndexedRandom;

use crate::leaf::Leaf;

pub fn pick(leaves: &[Leaf]) -> &Leaf {
    let mut rng = rand::rng();
    leaves.choose(&mut rng).unwrap()
}
