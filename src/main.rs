use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;

use rand::seq::IndexedRandom;
use saphyr::{LoadableYamlNode, Scalar, Yaml};

#[derive(Debug)]
enum LeafValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Null,
}

#[derive(Clone, Debug)]
enum PathNode {
    Key(String),
}

#[derive(Debug)]
struct Leaf {
    value: LeafValue,
    path: Vec<PathNode>,
}

fn main() {
    let args = env::args().collect::<Vec<String>>();
    let path = Path::new(args.get(1).expect("path argument is required"));

    let mut leaves = Vec::new();
    gather_leaves(path, &mut leaves);

    let pick = leaves.choose(&mut rand::rng()).unwrap();
    dbg!(pick);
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
        gather_leaves_from_file(path, leaves).unwrap_or_else(|e| {
            eprintln!("Error loading {}: {}", path.display(), e);
            std::process::exit(1);
        });
    }
}

fn gather_leaves_from_file(path: &Path, leaves: &mut Vec<Leaf>) -> Result<(), Box<dyn Error>> {
    let file_contents = fs::read_to_string(path)?;
    let yaml_docs = Yaml::load_from_str(&file_contents)?;

    for doc in yaml_docs {
        let mut path_nodes = Vec::new();
        gather_leaves_from_node(&doc, leaves, &mut path_nodes);
    }
    Ok(())
}

fn gather_leaves_from_node(node: &Yaml, leaves: &mut Vec<Leaf>, path_nodes: &mut Vec<PathNode>) {
    match node {
        Yaml::Mapping(mapping) => {
            for (key, val) in mapping {
                if let Yaml::Value(Scalar::String(s)) = key {
                    path_nodes.push(PathNode::Key(s.to_string()));
                    gather_leaves_from_node(val, leaves, path_nodes);
                    path_nodes.pop();
                }
            }
        }
        Yaml::Sequence(sequence) => {
            for item in sequence {
                gather_leaves_from_node(item, leaves, path_nodes);
            }
        }
        Yaml::Value(scalar) => {
            match scalar {
                Scalar::String(s) => {
                    leaves.push(Leaf { value: LeafValue::String(s.to_string()), path: path_nodes.clone() });
                }
                Scalar::Integer(i) => {
                    leaves.push(Leaf { value: LeafValue::Integer(*i), path: path_nodes.clone() });
                }
                Scalar::FloatingPoint(f) => {
                    leaves.push(Leaf { value: LeafValue::Float(**f), path: path_nodes.clone() });
                }
                Scalar::Boolean(b) => {
                    leaves.push(Leaf { value: LeafValue::Boolean(*b), path: path_nodes.clone() });
                }
                Scalar::Null => {
                    leaves.push(Leaf { value: LeafValue::Null, path: path_nodes.clone() });
                }
            }
        }
        _ => {}
    }
}
