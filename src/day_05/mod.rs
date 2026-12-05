use std::collections::{HashMap, HashSet};

use itertools::Itertools;

use crate::Solution;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

peg::parser! {
    grammar button_parser() for str {
        rule number() -> usize
            = n:$(['0'..='9']+) {? n.parse().or(Err("usize")) }

        rule mul() -> usize
            = "*" n:number() { n }

        rule div() -> usize
            = "/" n:number() { n }

        rule button() -> Button
            = "oct" { Button::Oct }
            / "bksp" { Button::Bksp }
            / l:number() "->" r:number() { Button::Replace(l, r) }
            / n:mul() { Button::Mul(n) }
            / n:div() { Button::Div(n) }
            / l:number() { Button::Append(l) }

        rule bracketed() -> Button
            = "[" b:button() "]" { b }

        pub rule button_list() -> Vec<Button>
            = l:(bracketed() ** " ") { l }
    }
}

fn get_buttons() -> Vec<Button> {
    let input = include_str!("input.txt");
    let line = input.lines().nth(0).unwrap();
    button_parser::button_list(line).unwrap()
}

impl Button {
    fn apply(self, input: usize) -> usize {
        let new = match self {
            Self::Append(app) => input * 10 + app,
            Self::Mul(mul) => input * mul,
            Self::Div(div) => input / div,
            Self::Replace(a, b) => {
                let source = input.to_string();
                let replaced = source.replace(&a.to_string(), &b.to_string());
                usize::from_str_radix(&replaced, 10).unwrap()
            }
            Self::Oct => {
                let oct = format!("{:o}", input);
                usize::from_str_radix(&oct, 10).unwrap()
            }
            Self::Bksp => input / 10,
        };
        if new <= 9999 { new } else { input }
    }
}

fn search(buttons: &[Button], input: usize, seen: &mut HashSet<usize>) {
    if seen.contains(&input) {
        return;
    }
    seen.insert(input);
    for button in buttons {
        search(buttons, button.apply(input), seen);
    }
}

pub struct Day5;

impl Solution for Day5 {
    fn problem1(&mut self) {
        let buttons = get_buttons();

        let sequences = (1..=3).flat_map(|n| {
            (0..n)
                .map(|_| buttons.iter().copied())
                .multi_cartesian_product()
        });

        let sum: usize = sequences
            .map(|seq| seq.iter().fold(0, |acc, op| op.apply(acc)))
            .collect::<HashSet<usize>>()
            .iter()
            .sum();

        println!("{:?}", sum)
    }

    fn problem2(&mut self) {
        let buttons = get_buttons();
        let mut seen = Default::default();
        search(&buttons, 0, &mut seen);
        let sum: usize = seen.iter().sum();
        println!("{:?}", sum)
    }
}
