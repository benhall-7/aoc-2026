use std::{
    collections::{HashMap, HashSet},
    iter::{self, Flatten},
};

use itertools::Itertools;
use nalgebra::{DMatrix, Matrix3, Point2, Vector2};

use crate::Solution;

type Graph = HashMap<i32, Vec<i32>>;

fn get_connections() -> Graph {
    let input = include_str!("input.txt");
    input
        .lines()
        .map(|line| {
            let [a, b] = line.split('-').next_array().unwrap();
            let prs = |src: &str| i32::from_str_radix(src, 10).unwrap();
            (prs(a), b.split(',').map(prs).collect())
        })
        .collect()
}

/// Adds reverse connections into the full connection list. Not necessarily complete
fn get_full_connetions() -> Graph {
    let connections = get_connections();
    let mut new_connections = connections.clone();
    for (k, vs) in connections.iter() {
        for v in vs {
            let rv_connections = new_connections.entry(*v).or_default();
            let _ = rv_connections.push_mut(*k);
        }
    }
    new_connections
}

fn get_edge_from_vertex(graph: &Graph, vertex: i32) -> Vec<i32> {
    assert_eq!(graph[&vertex].len(), 2);
    let mut path = vec![vertex];
    let mut seen = HashSet::from([vertex]);
    // add the first neighbor that has 2 or 3 connections and is not already in our list
    // if it had 2 connections, exit
    while let Some(current) = path.last() {
        let next = graph[current]
            .iter()
            .find(|node| {
                let neighbors = graph[node].len();
                (neighbors == 2 || neighbors == 3) && !seen.contains(node)
            })
            .unwrap();
        path.push(*next);
        seen.insert(*next);
        if graph[next].len() == 2 {
            break;
        }
    }
    path
}

fn next_row(graph: &Graph, row: &Vec<i32>, seen: &mut HashSet<i32>) -> Option<Vec<i32>> {
    let new_row: Option<Vec<i32>> = row
        .iter()
        .map(|node| {
            graph[node]
                .iter()
                .map(|n| *n)
                .find(|neighbor_node| !seen.contains(neighbor_node))
        })
        .collect();
    if let Some(inner) = &new_row {
        *seen = &*seen | &inner.iter().map(|n| *n).collect::<HashSet<i32>>();
    }
    new_row
}

fn get_grid(graph: &Graph, edge: Vec<i32>) -> DMatrix<i32> {
    let mut row = Some(edge.clone());
    let mut seen = HashSet::from_iter(edge.iter().map(|a| *a));
    let iterator = iter::from_fn(move || {
        let old_row = row.take();
        if let Some(inner) = &old_row {
            row = next_row(graph, inner, &mut seen);
        }
        old_row
    });
    DMatrix::from_row_iterator(edge.len(), edge.len(), iterator.flatten())
}

fn get_grid_from_input() -> DMatrix<i32> {
    let connections = get_full_connetions();
    // top-left corner, WLOG
    let mut corners_iter = connections.iter().filter(|c| c.1.len() == 2).map(|c| *c.0);
    let corner = corners_iter.next().unwrap();
    // let other_corners: HashSet<i32> = corners_iter.collect();
    // let edges = connections.iter().filter(|c| c.1.len() == 3).map(|c| *c.0);
    // just keep following the edge until we hit another corner, then we have one full side
    let edge = get_edge_from_vertex(&connections, corner);
    // then from there, work our way down to get a full square
    get_grid(&connections, edge)
}

fn get_point(matrix: &DMatrix<i32>, value: i32) -> Point2<f32> {
    let (h, w) = matrix.shape();
    let pos = matrix.iter().position(|cell| *cell == value).unwrap() as i32;
    let point = Point2::new(pos % w as i32, pos / h as i32);
    point.map(|c| c as f32)
}

pub struct Day6;

impl Solution for Day6 {
    fn problem1(&mut self) {
        let grid = get_grid_from_input();
        let (h, w) = grid.shape();
        let middle = grid[(h / 2, w / 2)];
        println!("{:?}", middle)
    }

    fn problem2(&mut self) {
        let grid = get_grid_from_input();
        let pt1 = get_point(&grid, 1);
        let pt2 = get_point(&grid, 2);
        let pt3 = get_point(&grid, 3);
        let pt2026 = get_point(&grid, 2026);
        let pts = Matrix3::from_columns(&[pt1, pt2, pt3].map(|pt| pt.to_homogeneous()));

        // translated
        let transl1 = Point2::new(47.0, 30.0);
        let transl2 = Point2::new(29.0, 59.0);
        let transl3 = Point2::new(56.0, 35.0);
        let translations =
            Matrix3::from_columns(&[transl1, transl2, transl3].map(|t| t.to_homogeneous()));

        let transform = translations * pts.try_inverse().unwrap();
        let transl2026 = transform * pt2026.to_homogeneous();

        println!(
            "2026: {:?}",
            (transl2026.x.round() as i32, transl2026.y.round() as i32)
        );
    }
}
