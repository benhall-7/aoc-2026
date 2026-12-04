use std::collections::HashSet;

use crate::Solution;

type Pattern = Vec<Option<char>>;

fn get_patterns() -> Vec<Pattern> {
    let input = include_str!("input.txt");
    input
        .lines()
        .into_iter()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '?' => None,
                    val => Some(val),
                })
                .collect()
        })
        .collect()
}

fn solve(pattern: &Pattern) -> usize {
    let min_size = 1.max(
        pattern
            .iter()
            .filter_map(|char| char.as_ref())
            .collect::<HashSet<_>>()
            .len(),
    );
    (min_size..pattern.len())
        .into_iter()
        .find(|size| {
            let mut slots: Vec<Option<char>> = vec![None; *size];
            let positions = pattern
                .iter()
                .enumerate()
                .filter_map(|(ind, chr)| chr.map(|c| (ind, c)));
            for (ind, chr) in positions {
                let slot_ind = ind % size;
                if let Some(inner) = slots[slot_ind]
                    && inner != chr
                {
                    return false;
                }
                slots[slot_ind] = Some(chr);
            }
            return true;
        })
        .unwrap_or(pattern.len())
}

pub struct Day4;

impl Solution for Day4 {
    fn problem1(&mut self) {
        let patterns = get_patterns();
        let sum: usize = patterns.iter().map(solve).sum();
        println!("{:?}", sum)
    }

    fn problem2(&mut self) {
        let patterns = get_patterns();
        let pattern: Vec<_> = patterns.into_iter().flatten().collect();
        let solution = solve(&pattern);
        println!("{}", solution)
    }
}
