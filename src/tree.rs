use std::path::Path;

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
        Node {
            kind: NodeKind::Leaf(LeafValue::Null),
            step: Some(Step::File(stem(path))),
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

enum LeafValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Null,
}

fn stem(path: &Path) -> String {
    path.file_stem().unwrap().to_string_lossy().into_owned()
}
