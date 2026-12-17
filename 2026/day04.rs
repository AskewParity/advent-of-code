use aoc::{read_input, run};

/*
 * TODO: do something smarter
 */

const YEAR: u16 = 2026;
const DAY: u8 = 4;

fn work(input: &[u8], k: usize) -> bool {
    let size: usize = input.len();

    for offset in 0..k {
        // step through cycles
        let mut idx: usize = offset;
        let mut letter: u8 = b'?';

        while idx < size {
            if input[idx] != b'?' {
                if letter == b'?' {
                    letter = input[idx];
                } else if letter != input[idx] {
                    return false;
                }
            }

            idx += k;
        }
    }

    true
}

fn min_ops(input: &str) -> usize {
    let size: usize = input.len();

    for k in 1..size {
        if work(input.as_bytes(), k) {
            return k;
        }
    }

    size
}

fn part1(input: &str) -> usize {
    input.lines().map(min_ops).sum()
}

fn part2(input: &str) -> usize {
    let barcode: String = input.lines().collect();
    min_ops(&barcode)
}

fn main() {
    let input = read_input(YEAR, DAY);
    run(1, || part1(&input));
    run(2, || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE1: &str = "rgbrgbrgbr";
    const ONE2: &str = "?rv";
    const ONE3: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const TWO1: &str = "";

    #[test]
    fn part1_example() {
        // individual checks
        assert_eq!(part1(ONE1), 3);
        assert_eq!(part1(ONE2), 2);
        // aggregate
        assert_eq!(part1(ONE3), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TWO1), 0);
    }
}
