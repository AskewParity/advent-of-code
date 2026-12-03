use aoc::{read_input, run};

use std::cmp;

const YEAR: u16 = 2026;
const DAY: u8 = 3;

fn is_square_rotated(x: usize, y: usize, dx: usize, dy: usize, grid: &Vec<Vec<char>>) -> bool {
    grid[y][x] == '#'
        && grid[y + dy][x + dx] == '#'
        && grid[y + dx + dy][x + dx - dy] == '#'
        && grid[y + dx][x - dy] == '#'
}

fn is_square(x: usize, y: usize, size: usize, grid: &Vec<Vec<char>>) -> bool {
    grid[y][x] == '#'
        && grid[y + size][x] == '#'
        && grid[y][x + size] == '#'
        && grid[y + size][x + size] == '#'
}

fn part1(input: &str) -> u64 {
    let grid: Vec<Vec<char>> = input.lines()
                            .map(|line| line.chars().collect())
                            .collect();
    let mut count: u64 = 0;

    let n = grid.len();
    let m = grid[0].len();
    for y in 0..n {
        for x in 0..m {
           let max_size: usize = cmp::min(n - y, m - x);
           for size in 1..max_size {
                if is_square(x, y, size, &grid)  {
                    count += 1;
                }
           }
        }
    }

    count
}

fn part2(input: &str) -> u64 {
    let grid: Vec<Vec<char>> = input.lines()
                            .map(|line| line.chars().collect())
                            .collect();
    let mut count: u64 = 0;

    let n = grid.len();
    let m = grid[0].len();
    for y in 0..n {
        for x in 0..m {
           for dx in 1..(m - x) {
               for dy in 0..=x {
                    if y + dx + dy >= n {
                        continue;
                    }

                    if is_square_rotated(x, y, dx, dy, &grid) {
                        count += 1;
                    }
               }
           }
        }
    }

    count
}

fn main() {
    let input = read_input(YEAR, DAY);
    run(1, || part1(&input));
    run(2, || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE1: &str = "#####
#####
#####
#####
#####";
    const ONE2: &str = "#...#
.....
..#.#
.....
#.#.#";
    const ONE3: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    const ONE4: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const TWO1: &str = "#######
#######
#######
#######
#######
#######
#######";

    const TWO2: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const TWO3: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const TWO4: &str = "#...#
.....
.....
.....
#...#";

    #[test]
    fn part1_example() {
        assert_eq!(part1(ONE1), 30);
        assert_eq!(part1(ONE2), 2);
        assert_eq!(part1(ONE3), 1);
        assert_eq!(part1(ONE4), 5);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TWO1), 196);
        assert_eq!(part2(TWO2), 5);
        assert_eq!(part2(TWO3), 6);
        assert_eq!(part2(TWO4), 1);
    }
}
