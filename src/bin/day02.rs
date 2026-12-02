use std::collections::HashMap;

fn total_distance(input: &str) -> usize {
    let c_map = "roygbv";
    let n = c_map.len();
    let mut prev = 'r';
    let mut total = 0;

    for ch in input.chars() {
        let ix_a = c_map.find(prev).unwrap();
        let ix_b = c_map.find(ch).unwrap();
        let distance = if ix_a < ix_b {
            ix_b - ix_a
        } else {
            n - ix_a + ix_b
        };

        total += distance;
        prev = ch;
    }

    total
}

fn rearranged(input: &str) -> String {
    let c_map = "rvbgyo";
    let mut map: HashMap<char, usize> = HashMap::new();
    let mut result = String::new();

    for ch in input.chars() {
        *map.entry(ch).or_insert(0) += 1;
    }

    for ch in c_map.chars() {
        let occ = map.get(&ch).copied().unwrap_or(0);
        result.extend(std::iter::repeat_n(ch, occ));
    }

    result
}

fn main() {
    let input = std::fs::read_to_string("inputs/day02.txt").unwrap();
    let total = total_distance(input.trim());
    println!("Part 1 result = {total}");
    let rea = rearranged(input.trim());
    let total_rea = total_distance(&rea);
    println!("Part 2 result = {total_rea}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puzzle_example() {
        assert_eq!(total_distance("obbvb"), 16);
    }

    #[test]
    fn full_cycle() {
        assert_eq!(total_distance("roygbv"), 11);
    }

    #[test]
    fn reverse_cycle() {
        assert_eq!(total_distance("vbgyor"), 30);
    }

    #[test]
    fn same_color_repeated() {
        assert_eq!(total_distance("vvvvvv"), 35);
    }

    #[test]
    fn single_legs() {
        assert_eq!(total_distance("o"), 1);
        assert_eq!(total_distance("r"), 6);
        assert_eq!(total_distance("v"), 5);
    }

    #[test]
    fn empty_input() {
        assert_eq!(total_distance(""), 0);
    }

    #[test]
    fn rearranged_examples() {
        assert_eq!(rearranged("rybryb"), "rrbbyy");
        assert_eq!(rearranged("vrvbvg"), "rvvvbg");
    }

    #[test]
    fn rearranged_distances() {
        let cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (input, expected) in cases {
            assert_eq!(
                total_distance(&rearranged(input)),
                expected,
                "input: {input}"
            );
        }
    }

    #[test]
    fn rearranged_empty() {
        assert_eq!(rearranged(""), "");
    }
}
