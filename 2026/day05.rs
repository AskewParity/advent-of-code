use std::collections::HashSet;

use aoc::{read_input, run};

const YEAR: u16 = 2026;
const DAY: u8 = 5;

enum Button {
    Append(u64),
    Div(u64),
    Mul(u64),
    Replace(String, String),
    Bksp,
    Oct,
    Nop,
}

fn parse_button(token: &str) -> Button {
    let slice = &token[1..token.len() - 1];

    if slice == "oct" {
        Button::Oct
    } else if slice == "bksp" {
        Button::Bksp
    } else if slice.strip_prefix('*').is_some() {
        let btn: u64 = slice
            .strip_prefix('*')
            .unwrap()
            .parse()
            .unwrap();
        Button::Mul(btn)
    } else if slice.strip_prefix('/').is_some() {
        let btn: u64 = slice
            .strip_prefix('/')
            .unwrap()
            .parse()
            .unwrap();
        Button::Div(btn)
    } else if slice.contains("->") {
        let (from, to) = slice.split_once("->").unwrap();
        Button::Replace(from.to_string(), to.to_string())
    } else {
        Button::Append(slice.parse().unwrap())
    }
}

fn operate(btn: &Button, out: u64) -> u64 {
    match btn {
        Button::Append(num) => format!("{out}{num}").parse().unwrap(),
        Button::Div(num) => out / num,
        Button::Mul(num) => out * num,
        Button::Replace(from, to) => out
            .to_string()
            .replace(from, to)
            .parse()
            .unwrap(),
        Button::Oct => format!("{out:o}").parse().unwrap(),
        Button::Bksp => out / 10, // same effect
        Button::Nop => out,
    }
}

fn calc(first: &Button, second: &Button, third: &Button) -> u64 {
    let mut out: u64 = 0;
    out = operate(first, out);
    out = operate(second, out);
    out = operate(third, out);
    out
}

fn part1(input: &str) -> u64 {
    let mut reachable: HashSet<u64> = HashSet::new();
    let mut buttons: Vec<Button> = input
        .split_whitespace()
        .map(parse_button)
        .collect();

    buttons.push(Button::Nop);

    for first in &buttons {
        for second in &buttons {
            for third in &buttons {
                reachable.insert(calc(first, second, third));
            }
        }
    }

    reachable.iter().sum()
}

fn part2(input: &str) -> u64 {
    let mut reachable = HashSet::new();
    let mut queue = vec![0];
    let buttons: Vec<Button> = input
        .split_whitespace()
        .map(parse_button)
        .collect();

    while let Some(cur) = queue.pop() {
        if reachable.contains(&cur) {
            continue;
        }

        reachable.insert(cur);

        for btn in &buttons {
            let out = operate(btn, cur);

            if out < 10000 {
                queue.push(out);
            }
        }
    }

    reachable.iter().sum()
}

fn main() {
    let input = read_input(YEAR, DAY);
    run(1, || part1(&input));
    run(2, || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    const TWO1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(ONE1), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TWO1), 35332647);
    }
}
