use std::env;
use std::fs;

fn import_data() -> Vec<Vec<char>> {
    let filename = env::args()
        .nth(1)
        .expect("Usage: cargo run -- <filename>");

    let contents = fs::read_to_string(&filename)
        .unwrap_or_else(|_| panic!("Failed to read {filename}"));

    contents
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect()
}

fn main() {
    let grid = import_data();
    let n = grid.len();
    let m = grid[0].len();
    println!("Loaded {n}x{m} grid");
    let mut count = 0;
    
    for i in 0..n-1 {
        for j in 0..m {
            if grid[i][j] == '#' {
               count += 1
            }
        }
    }

}
