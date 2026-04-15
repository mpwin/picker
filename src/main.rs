use std::env;
use std::fs;
use std::path::Path;

use rand::seq::IndexedRandom;
use saphyr::{LoadableYamlNode, Yaml};

struct Leaf {
    value: String,
}

fn main() {
    let args = env::args().collect::<Vec<String>>();
    let path = Path::new(args.get(1).expect("path argument is required"));

    let mut leaves = Vec::new();
    gather_leaves(path, &mut leaves);

    for leaf in &leaves {
        println!("Leaf : {}", leaf.value);
    }

    let pick = leaves.choose(&mut rand::rng()).unwrap();
    println!("Pick : {}", pick.value);
}

fn gather_leaves(path: &Path, leaves: &mut Vec<Leaf>) {
    if path.is_dir() {
        for entry in path.read_dir().expect("path.read_dir() failed") {
            if let Ok(entry) = entry {
                gather_leaves(&entry.path(), leaves);
            }
        }
    }

    if path.extension().is_some_and(|str| str == "yaml") {
        let yaml_docs = load_yaml(path).unwrap_or_else(|e| {
            eprintln!("Error loading {}: {}", path.display(), e);
            std::process::exit(1);
        });
        for doc in yaml_docs {
            gather_leaves_from_yaml(&doc, leaves);
        }
        println!("{}", path.display());
    }
}

fn gather_leaves_from_yaml(node: &Yaml, leaves: &mut Vec<Leaf>) {
    match node {
        Yaml::Mapping(mapping) => {
            for (_key, val) in mapping {
                gather_leaves_from_yaml(val, leaves);
            }
        }
        Yaml::Sequence(sequence) => {
            for item in sequence {
                gather_leaves_from_yaml(item, leaves);
            }
        }
        Yaml::Value(scalar) => {
            if let Some(str) = scalar.as_str() {
                leaves.push(Leaf { value: str.to_string() });
            }
        }
        _ => ()
    }
}

fn load_yaml(path: &Path) -> Result<Vec<Yaml>, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;
    let docs = Yaml::load_from_str(&contents)?;
    Ok(docs)
}
