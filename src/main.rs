mod day1;
mod day2;

use std::fs::read_to_string;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn read_line(filename: &str) -> String {
    read_to_string(filename).unwrap().trim().to_string()
}

fn main() {
    day1::run();
    day2::run();
}
