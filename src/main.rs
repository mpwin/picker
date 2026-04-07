use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let path = args.get(1).expect("path argument is required");

    let file_contents = fs::read_to_string(path).expect("failed to read file");
    println!("{file_contents}");
}
