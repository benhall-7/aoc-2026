use std::{
    collections::BTreeMap,
    ops::{Add, AddAssign},
};

use crate::Solution;

fn get_ids() -> Vec<i32> {
    let input = include_str!("input.txt");
    input
        .lines()
        .map(|line| i32::from_str_radix(&line, 10).expect("couldn't parse number"))
        .collect()
}

pub struct Day1;

impl Day1 {
    fn get_sorted_counts() -> Vec<(i32, i32)> {
        let ids = get_ids();
        let mut counts = ids
            .into_iter()
            .fold(BTreeMap::<i32, i32>::default(), |mut map, id| {
                map.entry(id).or_default().add_assign(1);
                map
            })
            .into_iter()
            .collect::<Vec<_>>();
        counts.sort_by_key(|(_, v)| -*v);
        counts
    }
}

impl Solution for Day1 {
    fn problem1(&mut self) {
        let counts = Self::get_sorted_counts();
        let most_common_3 = counts.iter().map(|(k, _)| *k).take(3);
        println!("{:?}", most_common_3.reduce(|a, b| a * b))
    }

    fn problem2(&mut self) {
        let counts = Self::get_sorted_counts();
        let most_common_3 = counts.iter().rev().map(|(k, _)| *k).take(3);
        println!("{:?}", most_common_3.reduce(|a, b| a * b))
    }
}
