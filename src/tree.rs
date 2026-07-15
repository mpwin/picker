use std::path::Path;

use saphyr::{LoadableYamlNode, Scalar, Yaml};

pub struct Tree {
    root: Node,
}

impl Tree {
    pub fn build(path: &Path) -> Self {
        Tree { root: Node::from_path(path) }
    }
}

struct Node {
    kind: NodeKind,
    step: Option<Step>,
}

impl Node {
    fn from_path(path: &Path) -> Self {
        if path.is_dir() {
            Node::from_dir(path)
        } else {
            Node::from_file(path)
        }
    }

    fn from_dir(path: &Path) -> Self {
        let children = path
            .read_dir()
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .map(|path| Node::from_path(&path))
            .collect();

        Node {
            kind: NodeKind::Branch(children),
            step: Some(Step::Directory(stem(path))),
        }
    }

    fn from_file(path: &Path) -> Self {
        Node::from_yaml_file(path)
    }

    fn from_yaml_file(path: &Path) -> Self {
        let file_contents = std::fs::read_to_string(path).unwrap();
        let yaml_docs = Yaml::load_from_str(&file_contents).unwrap();

        let children = yaml_docs
            .iter()
            .map(|doc| Node::from_yaml(doc, None))
            .collect();

        Node {
            kind: NodeKind::Branch(children),
            step: Some(Step::File(stem(path))),
        }
    }

    fn from_yaml(yaml: &Yaml, step: Option<Step>) -> Self {
        let kind = match yaml {
            Yaml::Mapping(mapping) => {
                let children = mapping
                    .iter()
                    .map(|(key, val)| Node::from_yaml(val, Some(Step::from_yaml(key))))
                    .collect();
                NodeKind::Branch(children)
            }
            Yaml::Sequence(sequence) => {
                let children = sequence
                    .iter()
                    .map(|item| Node::from_yaml(item, None))
                    .collect();
                NodeKind::Branch(children)
            }
            Yaml::Value(scalar) => NodeKind::Leaf(LeafValue::from_scalar(scalar)),
            _ => unreachable!(),
        };
        Node { kind, step }
    }
}

enum NodeKind {
    Branch(Vec<Node>),
    Leaf(LeafValue),
}

enum Step {
    Directory(String),
    File(String),
    Key(String),
}

impl Step {
    fn from_yaml(yaml: &Yaml) -> Step {
        match yaml {
            Yaml::Value(Scalar::String(s)) => Step::Key(s.to_string()),
            _ => unreachable!(),
        }
    }
}

enum LeafValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Null,
}

impl LeafValue {
    fn from_scalar(scalar: &Scalar) -> Self {
        match scalar {
            Scalar::String(s) => LeafValue::String(s.to_string()),
            Scalar::Integer(i) => LeafValue::Integer(*i),
            Scalar::FloatingPoint(f) => LeafValue::Float(**f),
            Scalar::Boolean(b) => LeafValue::Boolean(*b),
            Scalar::Null => LeafValue::Null,
        }
    }
}

fn stem(path: &Path) -> String {
    path.file_stem().unwrap().to_string_lossy().into_owned()
}
