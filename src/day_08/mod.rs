use std::collections::HashMap;

use crate::Solution;

const SEED: &str = "grbnkwpq";
const START: usize = 1349;
const LEN: usize = 16;

pub struct Day8;

/// Computes a 0-indexed triangle number
fn triangle(n: usize) -> usize {
    (n * (n + 1)) / 2
}

/// Largest b such that triangle(b) <= n.
fn inverse_triangle(n: usize) -> usize {
    ((8 * n + 1).isqrt() - 1) / 2
}

fn compute(n: usize, seen: &mut HashMap<usize, char>) -> char {
    if let Some(inner) = seen.get(&n) {
        return *inner;
    }
    if n < SEED.len() {
        let chr = SEED.chars().nth(n).unwrap();
        seen.insert(n, chr);
        return chr;
    }
    let index_for_tri = n - SEED.len();
    let tri_index = inverse_triangle(index_for_tri);
    let tri_range_start = triangle(tri_index);
    let range_index = index_for_tri - tri_range_start;
    // tri_index 3 is like [0,1,2,3], indexes become [3,2,1,0]
    let reverse_index = tri_index - range_index;
    let same_as = tri_index + reverse_index;
    compute(same_as, seen)
}

impl Solution for Day8 {
    fn problem1(&mut self) {
        let mut seen = Default::default();
        let start_index = START - 1;
        let pass: String = (start_index..start_index + LEN)
            .map(|ind| compute(ind, &mut seen))
            .collect();
        println!("{}", pass);
    }

    fn problem2(&mut self) {
        let mut seen = Default::default();
        let start_index = 100000000000000 + START - 1;
        let pass: String = (start_index..start_index + LEN)
            .map(|ind| compute(ind, &mut seen))
            .collect();
        println!("{}", pass);
    }
}
