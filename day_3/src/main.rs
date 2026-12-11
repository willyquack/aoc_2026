use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("large.txt")?;
    let reader = BufReader::new(file);
    let mut forest = Vec::new();
    let mut row_len = 0;
    let mut col_len = 0;
    for line in reader.lines() {
        let line = line?;
        row_len = line.len();
        for space in line.chars() {
            forest.push(space == '#');
        }
        col_len += 1;
    }

    let mut num_squares = 0;

    for row in 0..row_len {
        for col in 0..col_len {
            if !get_from_grid(forest.clone(), row, col, col_len)? {
                continue;
            }
            let pos = row * col_len + col;
            let mut until = (row + 1) * col_len - pos;
            if until == forest.len() {
                until = forest.len() - 1;
            }

            let distances = distances_to_next_trees(forest[pos..pos + until].to_vec());
            for dist in distances {
                let dist_usize: usize = dist.try_into().unwrap();
                let left_x = col;
                let right_x = col + dist_usize;
                let y = row + dist_usize;

                let left_corner = get_from_grid(forest.clone(), y, left_x, col_len)?;
                let right_corner = get_from_grid(forest.clone(), y, right_x, col_len)?;

                if left_corner && right_corner {
                    num_squares += 1;
                }
            }
        }
    }

    println!("Num squares: {}", num_squares);

    Ok(())
}

fn distances_to_next_trees(forest_row: Vec<bool>) -> Vec<i32> {
    let mut distances = Vec::<i32>::new();
    let mut dist = 0;
    for tree in forest_row.iter().skip(1) {
        dist += 1;
        if *tree == true {
            distances.push(dist);
        }
    }
    return distances;
}

fn get_from_grid(
    vector: Vec<bool>,
    row: usize,
    col: usize,
    total_cols: usize,
) -> Result<bool, String> {
    let index = row * total_cols + col;
    if index >= vector.len().try_into().unwrap() {
        return Ok(false)
    }
    return Ok(vector[index]);
}
