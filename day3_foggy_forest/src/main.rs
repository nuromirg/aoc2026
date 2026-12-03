use std::fs;

fn main() {
    let forest = fs::read_to_string("input.txt").expect("failed to read file");
    let grid: Vec<Vec<char>> = forest.lines().map(|line| line.chars().collect()).collect();

    let mut count = 0;
    for y1 in 0..grid.len() {
        for x1 in 0..grid[y1].len() {
            if !tree(&grid, y1, x1) {
                continue;
            }
            for y2 in y1 + 1..grid.len() {
                let d = y2 - y1;
                let x2 = x1 + d;
                if tree(&grid, y2, x2) && tree(&grid, y1, x2) && tree(&grid, y2, x1) {
                    count += 1;
                }
            }
        }
    }
    println!("squares in total={}", count);

    let mut trees = Vec::new();

    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == '#' {
                trees.push((x as i32, y as i32));
            }
        }
    }

    let mut vectorized_square_count = 0;
    for &(x1, y1) in &trees {
        for &(x2, y2) in &trees {
            if x1 == x2 && y1 == y2 {
                continue;
            }

            let dx = x2 - x1;
            let dy = y2 - y1;

            let x3 = x2 - dy;
            let y3 = y2 + dx;

            let x4 = x1 - dy;
            let y4 = y1 + dx;

            if tree_as_vec(&grid, y3, x3) && tree_as_vec(&grid, y4, x4) {
                vectorized_square_count += 1;
            }
        }
    }

    println!(
        "vectorized square in total = {}",
        vectorized_square_count / 4
    )
}

fn tree(grid: &[Vec<char>], y: usize, x: usize) -> bool {
    grid.get(y).and_then(|r| r.get(x)) == Some(&'#')
}

fn tree_as_vec(grid: &[Vec<char>], y: i32, x: i32) -> bool {
    if y < 0 || x < 0 {
        return false;
    }

    grid.get(y as usize).and_then(|r| r.get(x as usize)) == Some(&'#')
}
