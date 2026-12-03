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

fn count_square(grid: &[Vec<char>], n: usize, m: usize) -> i32 {
    let mut count = 0;
    
    for y in 0..n {
        for x in 0..m {
            if grid[y][x] == '#' {
                for x2 in x+1..m {
                    if grid[y][x2] == '#' {
                        let length= x2-x;
                        let y2 = y + length;
                        if y2<n && grid[y2][x] == '#' && grid[y2][x2] == '#' {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    count
}

fn losange_count(grid: &[Vec<char>], n: usize, m: usize) -> i32 {
    let mut count = 0;

    for y in 0..n {
        for x in 0..m {
            if grid[y][x] == '#' {
                for y2 in y+1..n {
                    for x2 in x+1..n {
                        if grid[y2][x2] == '#' {
                            let x_gap = x2 as isize - x as isize;
                            let y_gap = y2 as isize - y as isize;
                        
                            let y3 = y as isize + x_gap;
                            let x3 = x as isize - y_gap;
                            let x4 = x3 + x_gap;
                            let y4 = y3 + y_gap;

                            if 0<=y3 && y3 <n as isize 
                                && 0<=x3 && x3<m as isize 
                                && 0<=y4 && y4 <n as isize 
                                && 0<=x4 && x4 <m as isize {
                                if grid[y3 as usize][x3 as usize] == '#' && grid[y4 as usize][x4 as usize] == '#' {
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    count
}

fn main() {
    let grid = import_data();
    let n = grid.len();
    let m = grid[0].len();
    println!("Loaded {n}x{m} grid");
    let square_count = count_square(&grid, n, m);
    println!("Square count: {}", square_count);
    let losange_count = losange_count(&grid, n, m);
    println!("Losange count: {}", losange_count);
    let total = square_count+losange_count;
    println!("total count: {}", total);

}
