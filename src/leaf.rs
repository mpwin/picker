use std::path::Path;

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
            .map(Step::name)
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
    Directory(String),
    File(String),
    Key(String),
}

impl Step {
    pub fn from_directory(path: &Path) -> Self {
        Step::Directory(path.file_name().unwrap().to_string_lossy().into_owned())
    }

    pub fn from_file(path: &Path) -> Self {
        Step::File(path.file_stem().unwrap().to_string_lossy().into_owned())
    }

    fn name(&self) -> &str {
        match self {
            Step::Directory(s) | Step::File(s) | Step::Key(s) => s,
        }
    }
}
