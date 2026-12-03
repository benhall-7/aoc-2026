use std::collections::HashSet;

use itertools::Itertools;
use nalgebra::{DMatrix, Matrix, Matrix2, Matrix2x1, Point2};

use crate::Solution;

fn get_map() -> DMatrix<bool> {
    let input = include_str!("input.txt");
    let height = input.lines().count();
    let width = input.lines().next().unwrap().chars().count();

    DMatrix::from_row_iterator(
        height,
        width,
        input
            .lines()
            .flat_map(|line| line.chars().map(|c| c == '#')),
    )
}

pub struct Day3;

impl Solution for Day3 {
    fn problem1(&mut self) {
        let map = get_map();
        let (h, w) = map.shape();
        let trees: Vec<_> = (0..h)
            .cartesian_product(0..w)
            .into_iter()
            .filter_map(|coord| map.get(coord).and_then(|cell| cell.then_some(coord)))
            .collect();
        let squares: Vec<((usize, usize), usize)> = trees
            .iter()
            .flat_map(|&coord| {
                (1..)
                    .into_iter()
                    .map(move |size| {
                        let vertices = [
                            (coord.0, coord.1 + size),
                            (coord.0 + size, coord.1 + size),
                            (coord.0 + size, coord.1),
                        ];
                        (coord, size, vertices)
                    })
                    .take_while(|(_, _, vertices)| vertices.iter().all(|&v| map.get(v).is_some()))
                    .filter(|(_, _, vertices)| vertices.iter().all(|&v| map.get(v) == Some(&true)))
                    .map(|(coord, size, _)| (coord, size))
            })
            .collect();
        println!("{:?}", squares.len())
    }

    fn problem2(&mut self) {
        let map = get_map();
        let (h, w) = map.shape();
        let trees: HashSet<_> = (0..h)
            .cartesian_product(0..w)
            .into_iter()
            .filter_map(|coord| {
                map.get(coord)
                    .and_then(|cell| cell.then_some(Point2::new(coord.1 as i32, coord.0 as i32)))
            })
            .collect();
        let edges = trees
            .iter()
            .array_combinations() // check every pair of trees for a possible square
            .into_iter()
            .flat_map(|[a, b]| [[*a, *b], [*b, *a]])
            .filter(|[a, b]| {
                let displacement = *b - *a;
                let rot90 = Matrix2::new(0, -1, 1, 0);
                let pt3 = *b + rot90 * displacement;
                let pt4 = pt3 + rot90 * rot90 * displacement;
                trees.contains(&pt3) && trees.contains(&pt4)
            })
            .collect::<Vec<_>>();
        println!("{:?}", edges.len() / 4)
    }
}
