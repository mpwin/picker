use std::path::PathBuf;

#[derive(Debug)]
pub struct Leaf {
    pub value: LeafValue,
    pub steps: Vec<Step>,
}

impl std::fmt::Display for Leaf {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let steps = self
            .steps
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .join(" > ");
        write!(f, "{} : {}", steps, self.value)
    }
}

#[derive(Debug)]
pub enum LeafValue {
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
pub enum Step {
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
