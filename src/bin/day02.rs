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

fn main() {
    let input = std::fs::read_to_string("inputs/day02.txt").unwrap();
    let total = total_distance(input.trim());
    println!("{total}");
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
}
