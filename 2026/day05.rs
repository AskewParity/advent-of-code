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
    } else if let Some(n) = slice.strip_prefix('*') {
        Button::Mul(n.parse().unwrap())
    } else if let Some(n) = slice.strip_prefix('/') {
        Button::Div(n.parse().unwrap())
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
        Button::Bksp => out / 10, // dropping last digit <==> int div by 10
        Button::Nop => out,
    }
}

fn part1(input: &str) -> u64 {
    let mut reachable = HashSet::from([0]);
    let mut buttons: Vec<Button> = input
        .split_whitespace()
        .map(parse_button)
        .collect();

    buttons.push(Button::Nop);

    for _ in 0..3 {
        reachable = reachable
            .iter()
            .flat_map(|&v| {
                buttons
                    .iter()
                    .map(move |btn| operate(btn, v))
            })
            .collect()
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
        if !reachable.insert(cur) {
            continue;
        }

        queue.extend(
            buttons
                .iter()
                .map(|btn| operate(btn, cur))
                .filter(|&out| out < 10000),
        );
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
