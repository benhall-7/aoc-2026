use std::{
    cell::OnceCell,
    collections::{HashMap, HashSet, VecDeque},
};

use itertools::Itertools;
use nalgebra::{DMatrix, Point2};
use pathfinding::prelude::*;

use crate::Solution;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct State(Vec<Point2<usize>>);

struct Goals {
    shelters: State,
    distances: Vec<HashMap<Point2<usize>, usize>>,
}

struct Board {
    tiles: DMatrix<Tile>,
    goals: OnceCell<Goals>,
}

impl Board {
    fn positions(&self, tile: Tile) -> Vec<Point2<usize>> {
        let (h, w) = self.tiles.shape();
        (0..h)
            .cartesian_product(0..w)
            .into_iter()
            .filter_map(|(y, x)| {
                self.tiles
                    .get((y, x))
                    .filter(|cell| **cell == tile)
                    .map(|_| Point2::new(x, y))
            })
            .collect()
    }

    fn robots(&self) -> Vec<Point2<usize>> {
        self.positions(Tile::Robot)
    }

    fn shelters(&self) -> Vec<Point2<usize>> {
        self.positions(Tile::Shelter)
    }

    fn tile_at(&self, pt: Point2<usize>) -> Option<Tile> {
        self.tiles.get((pt.y, pt.x)).copied()
    }

    fn distances_from(&self, start: Point2<usize>) -> HashMap<Point2<usize>, usize> {
        let mut dist = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(pt) = queue.pop_front() {
            let next_dist = dist[&pt] + 1;
            for next in self.neighbors(pt) {
                if !dist.contains_key(&next) {
                    dist.insert(next, next_dist);
                    queue.push_back(next);
                }
            }
        }
        dist
    }

    fn goals(&self) -> &Goals {
        self.goals.get_or_init(|| {
            let shelters = State(
                self.robots()
                    .into_iter()
                    .map(|robot| {
                        let reachable: HashSet<_> =
                            bfs_reach(robot, |pt| self.neighbors(*pt)).collect();
                        self.shelters()
                            .into_iter()
                            .find(|shelter| reachable.contains(shelter))
                            .expect("each robot can reach a shelter")
                    })
                    .collect(),
            );
            let distances = shelters
                .0
                .iter()
                .map(|shelter| self.distances_from(*shelter))
                .collect();
            Goals {
                shelters,
                distances,
            }
        })
    }

    fn step(&self, pt: Point2<usize>, dy: isize, dx: isize) -> Point2<usize> {
        match (pt.y.checked_add_signed(dy), pt.x.checked_add_signed(dx)) {
            (Some(y), Some(x)) => {
                let next = Point2::new(x, y);
                match self.tile_at(next) {
                    Some(Tile::Crystal) | None => pt,
                    Some(_) => next,
                }
            }
            _ => pt,
        }
    }

    fn successors(&self, state: &State) -> Vec<(State, usize)> {
        [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .into_iter()
            .map(|(dy, dx)| {
                (
                    State(state.0.iter().map(|pt| self.step(*pt, dy, dx)).collect()),
                    1,
                )
            })
            .collect()
    }

    fn heuristic(&self, state: &State) -> usize {
        state
            .0
            .iter()
            .zip(&self.goals().distances)
            .map(|(pt, dist)| dist[pt])
            .max()
            .unwrap_or(0)
    }

    fn success(&self, state: &State) -> bool {
        state.0 == self.goals().shelters.0
    }

    fn neighbors(&self, pt: Point2<usize>) -> Vec<Point2<usize>> {
        let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        dirs.into_iter()
            .filter_map(|(dy, dx)| {
                let y = pt.y.checked_add_signed(dy)?;
                let x = pt.x.checked_add_signed(dx)?;
                let next = Point2::new(x, y);
                match self.tile_at(next) {
                    Some(Tile::Crystal) | None => None,
                    Some(_) => Some(next),
                }
            })
            .collect()
    }
}

fn parse_board(block: &str) -> Board {
    let h = block.lines().count();
    let w = block.lines().next().unwrap().len();
    Board {
        tiles: DMatrix::from_row_iterator(
            h,
            w,
            block.lines().flat_map(|line| {
                line.chars().map(|cell| match cell {
                    '.' => Tile::Path,
                    '#' => Tile::Crystal,
                    '@' => Tile::Robot,
                    'S' => Tile::Shelter,
                    _ => panic!("invalid char: {}", cell),
                })
            }),
        ),
        goals: OnceCell::new(),
    }
}

fn get_boards() -> Vec<Board> {
    include_str!("input.txt")
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(parse_board)
        .collect()
}

pub struct Day10;

impl Solution for Day10 {
    fn problem1(&mut self) {
        let product: usize = get_boards()
            .iter()
            .map(|board| {
                State(board.robots())
                    .0
                    .iter()
                    .zip(&board.goals().distances)
                    .map(|(robot, dist)| dist[robot])
                    .sum::<usize>()
            })
            .product();
        println!("{}", product);
    }

    fn problem2(&mut self) {
        let product: usize = get_boards()
            .iter()
            .map(|board| {
                let start = State(board.robots());
                let (_, cost) = astar(
                    &start,
                    |state| board.successors(state),
                    |state| board.heuristic(state),
                    |state| board.success(state),
                )
                .expect("a shared instruction sequence reaches every shelter");
                cost
            })
            .product();
        println!("{}", product);
    }
}
