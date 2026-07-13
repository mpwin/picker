use rand::seq::IndexedRandom;

use crate::leaf::Leaf;

pub fn pick(leaves: &[Leaf]) -> Option<&Leaf> {
    let mut rng = rand::rng();
    leaves.choose(&mut rng)
}
