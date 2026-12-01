use aoc::{read_input, run};

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;

const YEAR: u16 = 2026;
const DAY: u8 = 1;

fn hist_builder(input: &str) -> HashMap<u64, u64> {
    let mut hist: HashMap<u64, u64> = HashMap::new();
    let nums: Vec<u64> = input.lines()
                            .map(|line| line.parse::<u64>().unwrap())
                            .collect();

    for num in nums {
        *hist.entry(num).or_insert(0) += 1;
    }

    hist
}

fn part1(input: &str) -> u64 {
    let hist: HashMap<u64, u64> = hist_builder(input);
    let mut heap = BinaryHeap::new();

    for (value, uses) in &hist {
        // we push the reverse order of the tuple for easier comp
        heap.push((uses, value));
    }

    heap.pop().unwrap().1 * heap.pop().unwrap().1 * heap.pop().unwrap().1 
}

fn part2(input: &str) -> u64 {
    let hist: HashMap<u64, u64> = hist_builder(input);
    let mut heap = BinaryHeap::new();

    for (value, uses) in &hist {
        // we push the reverse order of the tuple for easier comp
        heap.push(Reverse((uses, value)));
    }

    heap.pop().unwrap().0.1 * heap.pop().unwrap().0.1 * heap.pop().unwrap().0.1 
}

fn main() {
    let input = read_input(YEAR, DAY);
    run(1, || part1(&input));
    run(2, || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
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
76\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
