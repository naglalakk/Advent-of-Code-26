use std::collections::BTreeSet;
use std::ops::Bound::{Excluded, Included};

fn main() {
    let input = std::fs::read_to_string("inputs/day03.txt").unwrap();
    let mut set: BTreeSet<(isize, isize)> = BTreeSet::new();
    let col_len = input.lines().next().unwrap().len().cast_signed();
    let mut squares = 0;
    let mut squares_2 = 0;

    for (row, line) in input.lines().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == '#' {
                set.insert((row.cast_signed(), col.cast_signed()));
            }
        }
    }

    for &(row, col) in &set {
        for &(_, col2) in set.range((Excluded(&(row, col)), Included(&(row, col_len)))) {
            let n = col2 - col;
            if set.contains(&(row + n, col)) && set.contains(&(row + n, col + n)) {
                squares += 1;
            }
        }
    }

    println!("Part 1 - Map contains: {squares} squares");

    for &(row, col) in &set {
        for &(row2, col2) in &set {
            if (row, col) != (row2, col2) {
                // Step from tree 1 to tree 2 (row/col offset)
                let (dr, dc) = (row2 - row, col2 - col);
                // Rotate the step
                let (rr, rc) = (-dc, dr);
                let p1 = (row + rr, col + rc);
                let p2 = (row2 + rr, col2 + rc);

                if set.contains(&p1) && set.contains(&p2) {
                    squares_2 += 1;
                }
            }
        }
    }

    // Each square is found once per side (4 times), so divide by 4
    squares_2 /= 4;

    println!("Part 2 - Map contains: {squares_2} squares");
}
