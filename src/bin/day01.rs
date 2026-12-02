use std::cmp::Reverse;
use std::collections::HashMap;

fn count_ids(input: &str) -> HashMap<i64, i64> {
    let mut map = HashMap::new();

    for line in input.lines() {
        let trimmed = line.trim();
        let number = trimmed.parse().unwrap();
        *map.entry(number).or_insert(0) += 1;
    }

    map
}

fn main() {
    let input = std::fs::read_to_string("inputs/day01.txt").unwrap();
    let hmap = count_ids(&input);
    let mut pairs: Vec<(i64, i64)> = hmap.into_iter().collect();
    pairs.sort_by_key(|p| Reverse(p.1));
    let result: i64 = pairs.iter().take(3).map(|p| p.0).product();
    println!("Part 1 result = {result}");
    pairs.sort_by_key(|p| p.1);
    let result_2: i64 = pairs.iter().take(3).map(|p| p.0).product();
    println!("Part 2 result = {result_2}");
}
