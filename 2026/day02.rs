use aoc::{read_input, run};

const YEAR: u16 = 2026;
const DAY: u8 = 2;

const ORDER: &str = "rvbgyo";

fn location(c: char) -> u64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("UNEXPECTED CHAR SHOULD NOT HAPPEN {c:?}"),
    }
}

fn part1(input: &str) -> u64 {
    let sanitized = input.trim();
    let mut cur_loc: u64 = 0;
    let mut dist: u64    = 0;
    // we just need to do some modular arithmetic
    for c in sanitized.chars() {
        // do nothing for now
        let next_loc = location(c);

        if next_loc <= cur_loc {
            dist += 6 + next_loc - cur_loc;
        } else {
            dist += next_loc - cur_loc;
        }

        cur_loc = next_loc;
    }
    
    dist
}

fn part2(input: &str) -> u64 {
    let mut chars: Vec<char> = input.trim().chars().collect();
    chars.sort_by_key(|&c| ORDER.find(c));

    let s: String = chars.into_iter().collect();

    part1(&s)
}

fn main() {
    let input = read_input(YEAR, DAY);
    run(1, || part1(&input));
    run(2, || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "obbvb";
    const TWO1: &str = "rybryb";
    const TWO2: &str = "vrvbvg";
    const TWO3: &str = "groovyyoyo";
    const TWO4: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TWO1), 32);
        assert_eq!(part2(TWO2), 33);
        assert_eq!(part2(TWO3), 55);
        assert_eq!(part2(TWO4), 103);
    }
}
