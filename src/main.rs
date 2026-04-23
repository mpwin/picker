use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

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

impl std::fmt::Display for LeafValue {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            LeafValue::String(s) => write!(f, "{s}"),
            LeafValue::Integer(i) => write!(f, "{i}"),
            LeafValue::Float(n) => write!(f, "{n}"),
            LeafValue::Boolean(b) => write!(f, "{b}"),
            LeafValue::Null => write!(f, "Null"),
        }
    }
}

#[derive(Clone, Debug)]
enum Step {
    Directory(PathBuf),
    File(PathBuf),
    Key(String),
}

impl std::fmt::Display for Step {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Step::Directory(p) => write!(f, "{}", p.file_name().unwrap().to_string_lossy()),
            Step::File(p) => write!(f, "{}", p.file_stem().unwrap().to_string_lossy()),
            Step::Key(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Debug)]
struct Leaf {
    value: LeafValue,
    steps: Vec<Step>,
}

impl std::fmt::Display for Leaf {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let steps = self.steps
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .join(" > ");
        write!(f, "{} : {}", steps, self.value)
    }
}

fn main() {
    let args = env::args().collect::<Vec<String>>();
    let path = Path::new(args.get(1).expect("path argument is required"));

    let mut leaves = Vec::new();
    let mut steps = Vec::new();
    walk(path, &mut leaves, &mut steps);
    println!("Uniform Pick | {} Leaves", leaves.len());

    let pick = leaves.choose(&mut rand::rng()).unwrap();
    println!("{pick}");
}

fn walk(path: &Path, leaves: &mut Vec<Leaf>, steps: &mut Vec<Step>) {
    if path.is_dir() {
        steps.push(Step::Directory(path.to_path_buf()));
        for entry in path.read_dir().expect("path.read_dir() failed") {
            if let Ok(entry) = entry {
                walk(&entry.path(), leaves, steps);
            }
        }
        steps.pop();
    }

    if path.extension().is_some_and(|s| s == "yaml") {
        steps.push(Step::File(path.to_path_buf()));
        gather_leaves_from_file(path, leaves, steps).unwrap_or_else(|e| {
            eprintln!("Error loading {}: {}", path.display(), e);
            std::process::exit(1);
        });
        steps.pop();
    }
}

fn gather_leaves_from_file(
    path: &Path,
    leaves: &mut Vec<Leaf>,
    steps: &mut Vec<Step>,
) -> Result<(), Box<dyn Error>> {
    let file_contents = fs::read_to_string(path)?;
    let yaml_docs = Yaml::load_from_str(&file_contents)?;

    for doc in yaml_docs {
        gather_leaves_from_node(&doc, leaves, steps);
    }
    Ok(())
}

fn gather_leaves_from_node(node: &Yaml, leaves: &mut Vec<Leaf>, steps: &mut Vec<Step>) {
    match node {
        Yaml::Mapping(mapping) => {
            for (key, val) in mapping {
                if let Yaml::Value(Scalar::String(s)) = key {
                    steps.push(Step::Key(s.to_string()));
                    gather_leaves_from_node(val, leaves, steps);
                    steps.pop();
                }
            }
        }
        Yaml::Sequence(sequence) => {
            for item in sequence {
                gather_leaves_from_node(item, leaves, steps);
            }
        }
        Yaml::Value(scalar) => match scalar {
            Scalar::String(s) => {
                leaves.push(Leaf {
                    value: LeafValue::String(s.to_string()),
                    steps: steps.clone(),
                });
            }
            Scalar::Integer(i) => {
                leaves.push(Leaf {
                    value: LeafValue::Integer(*i),
                    steps: steps.clone(),
                });
            }
            Scalar::FloatingPoint(f) => {
                leaves.push(Leaf {
                    value: LeafValue::Float(**f),
                    steps: steps.clone(),
                });
            }
            Scalar::Boolean(b) => {
                leaves.push(Leaf {
                    value: LeafValue::Boolean(*b),
                    steps: steps.clone(),
                });
            }
            Scalar::Null => {
                leaves.push(Leaf {
                    value: LeafValue::Null,
                    steps: steps.clone(),
                });
            }
        },
        _ => {}
    }
}
