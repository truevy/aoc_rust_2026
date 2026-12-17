use std::collections::HashSet;
use std::env;
use std::fs;
use std::time::Instant;

fn main() {
    let start = Instant::now();
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    eprintln!("[INFO] reading forest map from {}", path);

    // de
    let contents = fs::read_to_string(&path).expect("could not read the input file");
    eprintln!("[DEBUG] recieved {} bytes", contents.len());

    let grid: Vec<Vec<u8>> = contents
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim_end().as_bytes().to_vec())
        .collect();
    eprintln!(
        "[DEBUG] gird is {} rows by {} columns",
        grid.len(),
        grid.first().map(|r| r.len()).unwrap_or(0)
    );

    let mut trees: HashSet<(usize, usize)> = HashSet::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, ch) in row.iter().enumerate() {
            if *ch == b'#' {
                trees.insert((r, c));
            }
        }
    }
    eprintln!("[INFO] found {} trees total", trees.len());

    let mut squares: u64 = 0;
    let mut pairs_checked: u64 = 0;
    for (r, row) in grid.iter().enumerate() {
        let cols: Vec<usize> = row
            .iter()
            .enumerate()
            .filter(|(_, ch)| **ch == b'#')
            .map(|(c, _)| c)
            .collect();
        let before = squares;
        for i in 0..cols.len() {
            for j in (i + 1)..cols.len() {
                let left = cols[i];
                let right = cols[j];
                let side_lenght = right - left;
                pairs_checked += 1;
                if trees.contains(&(r + side_lenght, left))
                    && trees.contains(&(r + side_lenght, right))
                {
                    squares += 1;
                    eprintln!(
                        "[TRACE] square at top-left=({}, {}) side={} running total={}",
                        r, left, side_lenght, squares
                    );
                }
            }
        }
        eprintln!(
            "[DEBUG] row {:>3}: {} trees, {} new sqaures",
            r,
            cols.len(),
            squares - before
        );
    }

    eprintln!(
        "[INFO] checked {} seperate tree pairs in {:?}",
        pairs_checked,
        start.elapsed()
    );
    println!("{}", squares);
}