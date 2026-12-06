// https://adventofcode.com/2026/day/1

use std::collections::HashMap;

fn part1(input: &str) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for line in input.lines() {
        let n: u64 = line.parse().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u64, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_id, count)| count);
    pairs.reverse();

    pairs[0].0 * pairs[1].0 * pairs[2].0
}

fn part2(input: &str) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for line in input.lines() {
        let n: u64 = line.parse().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u64, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_id, count)| count);

    pairs[0].0 * pairs[1].0 * pairs[2].0
}

fn main() {
    let input = aoc2026::read_input(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        // The three most common IDs are 57, 43 and 76: 57 * 43 * 76 = 186276
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
