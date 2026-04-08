use std::env;
use std::fs;

use saphyr::{LoadableYamlNode, Yaml};

fn main() {
    let args = env::args().collect::<Vec<String>>();
    let path = args.get(1).expect("path argument is required");

    let yaml_data = load_yaml(path).unwrap_or_else(|e| {
        eprintln!("Error loading {path}: {e}");
        std::process::exit(1);
    });

    dbg!(yaml_data);
}

fn load_yaml(path: &str) -> Result<Vec<Yaml>, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;
    let docs = Yaml::load_from_str(&contents)?;
    Ok(docs)
}
