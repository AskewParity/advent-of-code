use aoc::{read_input, run};

const YEAR: u16 = __YEAR__;
const DAY: u8 = __DAY__;

fn part1(input: &str) -> u64 {
    let _ = input;
    0
}

fn part2(input: &str) -> u64 {
    let _ = input;
    0
}

fn main() {
    let input = read_input(YEAR, DAY);
    run(1, || part1(&input));
    run(2, || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
