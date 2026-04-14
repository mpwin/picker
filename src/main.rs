use std::env;
use std::fs;
use std::path::Path;

use rand::seq::IndexedRandom;
use saphyr::{LoadableYamlNode, Yaml};

fn main() {
    let args = env::args().collect::<Vec<String>>();
    let path = Path::new(args.get(1).expect("path argument is required"));

    gather_leaves(path);

    // let pick = leaves.choose(&mut rand::rng()).unwrap();
    // dbg!(pick);
}

fn gather_leaves(path: &Path) {
    if path.is_dir() {
        for entry in path.read_dir().expect("path.read_dir() failed") {
            if let Ok(entry) = entry {
                gather_leaves(&entry.path());
            }
        }
    }

    if path.extension().is_some_and(|str| str == "yaml") {
        let yaml_data = load_yaml(path).unwrap_or_else(|e| {
            eprintln!("Error loading {}: {}", path.display(), e);
            std::process::exit(1);
        });
        println!("{}", path.display());
    }
}

fn load_yaml(path: &Path) -> Result<Vec<Yaml>, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;
    let docs = Yaml::load_from_str(&contents)?;
    Ok(docs)
}

fn collect_leaves<'a>(yaml_docs: &'a Vec<Yaml<'a>>) -> Vec<&'a Yaml<'a>> {
    fn recurse<'a>(node: &'a Yaml<'a>, leaves: &mut Vec<&'a Yaml<'a>>) {
        match node {
            Yaml::Mapping(map) => {
                for (_key, val) in map {
                    recurse(val, leaves);
                }
            }
            Yaml::Sequence(seq) => {
                for item in seq {
                    recurse(item, leaves);
                }
            }
            leaf => leaves.push(leaf),
        }
    }

    let mut leaves = Vec::new();
    for doc in yaml_docs {
        recurse(doc, &mut leaves);
    }
    leaves
}
