use std::path::Path;

use saphyr::{LoadableYamlNode, Scalar, Yaml};

pub struct Tree {
    root: Node,
}

impl Tree {
    pub fn build(path: &Path) -> Self {
        Tree { root: Node::from_path(path) }
    }

    pub fn descend(&self, mut choose: impl FnMut(usize) -> usize) -> Option<Leaf<'_>> {
        let mut node = &self.root;
        let mut steps = Vec::new();

        loop {
            if let Some(step) = &node.step {
                steps.push(step);
            }

            match &node.kind {
                NodeKind::Branch(children) => {
                    let child = children.get(choose(children.len())).unwrap();
                    node = child;
                }
                NodeKind::Leaf(value) => {
                    return Some(Leaf { value, steps })
                }
            }
        }
    }

    pub fn leaves(&self) -> Vec<Leaf<'_>> {
        let mut leaves = Vec::new();
        let mut steps = Vec::new();
        self.root.collect_leaves(&mut leaves, &mut steps);
        leaves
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
        match path.extension().and_then(|ext| ext.to_str()) {
            Some("txt") | Some("text") => Node::from_text_file(path),
            Some("yml") | Some("yaml") => Node::from_yaml_file(path),
            _ => unreachable!("unsupported file type: {}", path.display()),
        }
    }

    fn from_text_file(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap();

        Node {
            kind: NodeKind::Leaf(LeafValue::Text(text.trim().to_string())),
            step: Some(Step::File(stem(path))),
        }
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

    fn collect_leaves<'a>(&'a self, leaves: &mut Vec<Leaf<'a>>, steps: &mut Vec<&'a Step>) {
        if let Some(step) = &self.step {
            steps.push(step);
        }

        match &self.kind {
            NodeKind::Branch(children) => {
                for child in children {
                    child.collect_leaves(leaves, steps);
                }
            }
            NodeKind::Leaf(value) => {
                leaves.push(Leaf { value, steps: steps.clone() });
            }
        }

        if self.step.is_some() {
            steps.pop();
        }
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

    fn name(&self) -> &str {
        match self {
            Step::Directory(s) | Step::File(s) | Step::Key(s) => s,
        }
    }
}

pub struct Leaf<'a> {
    value: &'a LeafValue,
    steps: Vec<&'a Step>,
}

impl std::fmt::Display for Leaf<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let steps = self
            .steps
            .iter()
            .map(|step| step.name())
            .collect::<Vec<_>>()
            .join(" > ");
        let separator = if self.value.is_block() { "\n\n" } else { " : " };
        write!(f, "{}{}{}", steps, separator, self.value)
    }
}

enum LeafValue {
    Text(String),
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

    fn is_block(&self) -> bool {
        matches!(self, LeafValue::Text(_))
    }
}

impl std::fmt::Display for LeafValue {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            LeafValue::Text(s) => write!(f, "{s}"),
            LeafValue::String(s) => write!(f, "{s}"),
            LeafValue::Integer(i) => write!(f, "{i}"),
            LeafValue::Float(n) => write!(f, "{n}"),
            LeafValue::Boolean(b) => write!(f, "{b}"),
            LeafValue::Null => write!(f, "Null"),
        }
    }
}

fn stem(path: &Path) -> String {
    path.file_stem().unwrap().to_string_lossy().into_owned()
}
