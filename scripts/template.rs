// https://adventofcode.com/2026/day/{{DAY}}

fn part1(_input: &str) -> u64 {
    todo!()
}

fn part2(_input: &str) -> u64 {
    todo!()
}

fn main() {
    let input = aoc2026::read_input({{DAY}});
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text between the quotes.
    const EXAMPLE: &str = "\
";

    #[test]
    #[ignore = "fill in EXAMPLE and the expected answer, then delete this line"]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    #[ignore = "fill in EXAMPLE and the expected answer, then delete this line"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
