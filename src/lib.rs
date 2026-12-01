use std::env;
use std::fs::File;
use std::io;
use std::io::BufReader;
use std::io::BufRead;

pub fn read_input(name: &str) -> io::Result<Vec<String>> {
    let args: Vec<String> = env::args().collect();

    let default_file = format!("input/{name}.txt");
    let input_file = args.get(1).unwrap_or(&default_file);

    BufReader::new(File::open(input_file)?).lines().collect()
}
