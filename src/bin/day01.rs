// https://adventofcode.com/2026/day/1

fn part1(_input: &str) -> u64 {
    todo!()
}

fn part2(_input: &str) -> u64 {
    todo!()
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
    #[ignore = "unlocks after part 1: fill in the expected answer, then delete this line"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
