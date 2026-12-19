use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{LazyLock, Mutex},
};

use itertools::Itertools;
use nalgebra::{DMatrix, Point2};

use crate::Solution;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Trace(Trace),
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    Horizontal,
    Vertical,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Trace {
    fn cost(&self) -> usize {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::TopLeft => 5,
            Trace::TopRight => 7,
            Trace::BottomLeft => 11,
            Trace::BottomRight => 13,
        }
    }

    fn connects_top(&self) -> bool {
        matches!(self, Vertical | BottomLeft | BottomRight)
    }

    fn connects_right(&self) -> bool {
        matches!(self, Horizontal | TopLeft | BottomLeft)
    }

    fn connects_bottom(&self) -> bool {
        matches!(self, Vertical | TopLeft | TopRight)
    }

    fn connects_left(&self) -> bool {
        matches!(self, Horizontal | TopRight | BottomRight)
    }

    fn connects_toward(&self, from: Point2<usize>, to: Point2<usize>) -> bool {
        if to.x == from.x && to.y + 1 == from.y {
            self.connects_top()
        } else if to.y == from.y && to.x == from.x + 1 {
            self.connects_right()
        } else if to.x == from.x && to.y == from.y + 1 {
            self.connects_bottom()
        } else if to.y == from.y && to.x + 1 == from.x {
            self.connects_left()
        } else {
            false
        }
    }
}

use Trace::*;

/// A run of known traces between two unknown cells.
#[derive(Debug, Clone)]
struct Segment {
    start: Point2<usize>,
    end: Point2<usize>,
    len: usize,
    path: Vec<Point2<usize>>,
}

impl Segment {
    fn other_end(&self, pt: Point2<usize>) -> Point2<usize> {
        if pt == self.start {
            self.end
        } else {
            self.start
        }
    }
}

fn neighbor(pt: Point2<usize>, dy: isize, dx: isize) -> Option<Point2<usize>> {
    let y = pt.y.checked_add_signed(dy)?;
    let x = pt.x.checked_add_signed(dx)?;
    Some(Point2::new(x, y))
}

/// A contiguous group of damaged traces.
struct Region {
    cells: HashSet<Point2<usize>>,
}

impl Region {
    /// Segment endpoints that lie inside this region.
    fn endpoints(&self, segments: &HashMap<Point2<usize>, Segment>) -> Vec<Point2<usize>> {
        self.cells
            .iter()
            .copied()
            .filter(|pt| segments.contains_key(pt))
            .collect()
    }

    /// Every simple path from `start` to another endpoint, staying inside this region.
    /// A path stops at the first other endpoint, because that cell has only one
    /// connection left inside the region.
    fn paths_from_endpoint(
        &self,
        endpoints: &HashSet<Point2<usize>>,
        start: Point2<usize>,
    ) -> Vec<Vec<Point2<usize>>> {
        let mut paths = Vec::new();
        let mut path = vec![start];
        let mut used = HashSet::from([start]);
        self.extend_endpoint_paths(endpoints, &mut path, &mut used, &mut paths);
        paths
    }

    fn extend_endpoint_paths(
        &self,
        endpoints: &HashSet<Point2<usize>>,
        path: &mut Vec<Point2<usize>>,
        used: &mut HashSet<Point2<usize>>,
        paths: &mut Vec<Vec<Point2<usize>>>,
    ) {
        let current = *path.last().unwrap();
        let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (dy, dx) in dirs {
            let Some(next) = neighbor(current, dy, dx) else {
                continue;
            };
            if !self.cells.contains(&next) || used.contains(&next) {
                continue;
            }
            path.push(next);
            if endpoints.contains(&next) {
                paths.push(path.clone());
            } else {
                used.insert(next);
                self.extend_endpoint_paths(endpoints, path, used, paths);
                used.remove(&next);
            }
            path.pop();
        }
    }

    /// Every way to pair the endpoints with paths that together cover every cell.
    fn solutions(&self, segments: &HashMap<Point2<usize>, Segment>) -> Vec<RegionSolution> {
        let endpoints: HashSet<_> = self.endpoints(segments).into_iter().collect();
        let mut solutions = Vec::new();
        let mut chosen = Vec::new();
        self.collect_solutions(&self.cells, &endpoints, &mut chosen, &mut solutions);
        solutions
    }

    fn collect_solutions(
        &self,
        remaining: &HashSet<Point2<usize>>,
        endpoints: &HashSet<Point2<usize>>,
        chosen: &mut Vec<Vec<Point2<usize>>>,
        solutions: &mut Vec<RegionSolution>,
    ) {
        if endpoints.is_empty() {
            if remaining.is_empty() {
                solutions.push(RegionSolution {
                    paths: chosen.clone(),
                });
            }
            return;
        }

        let start = *endpoints
            .iter()
            .min_by_key(|pt| (pt.x, pt.y))
            .expect("endpoints is non-empty");
        let subregion = Region {
            cells: remaining.clone(),
        };
        for path in subregion.paths_from_endpoint(endpoints, start) {
            let dest = *path.last().unwrap();
            let mut next_cells = remaining.clone();
            for pt in &path {
                next_cells.remove(pt);
            }
            let mut next_ends = endpoints.clone();
            next_ends.remove(&start);
            next_ends.remove(&dest);
            chosen.push(path);
            self.collect_solutions(&next_cells, &next_ends, chosen, solutions);
            chosen.pop();
        }
    }
}

/// One covering of a region: paths that pair every endpoint and use every cell.
#[derive(Debug, Clone)]
struct RegionSolution {
    paths: Vec<Vec<Point2<usize>>>,
}

impl RegionSolution {
    /// A path that joins both ends of a known segment closes a loop inside this region.
    fn joins_segment_ends(&self, segments: &HashMap<Point2<usize>, Segment>) -> bool {
        self.paths.iter().any(|path| {
            let start = path[0];
            let end = *path.last().unwrap();
            segments[&start].other_end(start) == end
        })
    }
}

#[derive(Clone)]
struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        true
    }

    fn components(&mut self) -> usize {
        (0..self.parent.len())
            .filter(|&i| self.find(i) == i)
            .count()
    }
}

fn trace_between(pt: Point2<usize>, a: Point2<usize>, b: Point2<usize>) -> Trace {
    let connects = |other: Point2<usize>| (other.y as isize - pt.y as isize, other.x as isize - pt.x as isize);
    let dirs = [connects(a), connects(b)];
    let top = dirs.contains(&(-1, 0));
    let right = dirs.contains(&(0, 1));
    let bottom = dirs.contains(&(1, 0));
    let left = dirs.contains(&(0, -1));
    match (top, right, bottom, left) {
        (true, false, true, false) => Vertical,
        (false, true, false, true) => Horizontal,
        (false, true, true, false) => TopLeft,
        (false, false, true, true) => TopRight,
        (true, true, false, false) => BottomLeft,
        (true, false, false, true) => BottomRight,
        _ => panic!("trace at {pt:?} does not connect {a:?} and {b:?}"),
    }
}

fn known_neighbor(segment: &Segment, pt: Point2<usize>) -> Point2<usize> {
    if pt == segment.start {
        segment.path[0]
    } else {
        *segment.path.last().unwrap()
    }
}

fn apply_region_solution(
    uf: &mut UnionFind,
    solution: &RegionSolution,
    endpoint_index: &HashMap<Point2<usize>, usize>,
    last_region: bool,
) -> bool {
    for path in &solution.paths {
        let a = endpoint_index[&path[0]];
        let b = endpoint_index[path.last().unwrap()];
        if uf.find(a) == uf.find(b) {
            if !last_region {
                return false;
            }
        } else {
            uf.union(a, b);
        }
    }
    !last_region || uf.components() == 1
}

fn search_loop(
    solutions: &[Vec<RegionSolution>],
    endpoint_index: &HashMap<Point2<usize>, usize>,
    solved: &mut [bool],
    chosen: &mut [usize],
    uf: &UnionFind,
) -> bool {
    if solved.iter().all(|&done| done) {
        return true;
    }

    let region = (0..solved.len())
        .filter(|&i| !solved[i])
        .min_by_key(|&i| solutions[i].len())
        .expect("an unsolved region remains");
    let last_region = solved.iter().filter(|&&done| done).count() + 1 == solved.len();

    for (index, solution) in solutions[region].iter().enumerate() {
        let mut next = uf.clone();
        if !apply_region_solution(&mut next, solution, endpoint_index, last_region) {
            continue;
        }
        solved[region] = true;
        chosen[region] = index;
        if search_loop(solutions, endpoint_index, solved, chosen, &next) {
            return true;
        }
        solved[region] = false;
    }
    false
}

struct Board(DMatrix<Tile>);

impl Board {
    fn cost(&self) -> usize {
        let (h, w) = self.0.shape();
        let mut sum = 0;
        for y in 0..h {
            for x in 0..w {
                let mul = 1 + y + 1000 * x;
                let tile = self.0.get((y, x)).unwrap();
                match tile {
                    Tile::Obstruction | Tile::Unknown => {}
                    Tile::Trace(trace) => sum += trace.cost() * mul,
                }
            }
        }
        sum
    }
}

fn get_board() -> Board {
    let input = include_str!("input.txt");
    let h = input.lines().count();
    let w = input.lines().nth(0).unwrap().len();
    Board(DMatrix::from_row_iterator(
        h,
        w,
        input.lines().flat_map(|line| {
            line.chars().map(|cell| match cell {
                '.' => Tile::Unknown,
                '#' => Tile::Obstruction,
                '-' => Tile::Trace(Trace::Horizontal),
                '|' => Tile::Trace(Trace::Vertical),
                '7' => Tile::Trace(Trace::TopRight),
                'J' => Tile::Trace(Trace::BottomRight),
                'L' => Tile::Trace(Trace::BottomLeft),
                'F' => Tile::Trace(Trace::TopLeft),
                _ => panic!("invalid char: {}", cell),
            })
        }),
    ))
}

impl Board {
    fn get_unknowns(&self) -> HashSet<Point2<usize>> {
        let (h, w) = self.0.shape();
        (0..h)
            .cartesian_product(0..w)
            .into_iter()
            .filter_map(|(y, x)| {
                self.0
                    .get((y, x))
                    .filter(|tile| matches!(tile, Tile::Unknown))
                    .map(|_| Point2::new(x, y))
            })
            .collect()
    }

    fn tile_at(&self, pt: Point2<usize>) -> Option<Tile> {
        self.0.get((pt.y, pt.x)).copied()
    }

    /// Contiguous groups of damaged traces
    fn unknown_regions(&self) -> Vec<Region> {
        let mut remaining = self.get_unknowns();
        let mut regions = Vec::new();
        let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];

        while let Some(&start) = remaining.iter().next() {
            remaining.remove(&start);
            let mut region = HashSet::from([start]);
            let mut queue = VecDeque::from([start]);
            while let Some(pt) = queue.pop_front() {
                for (dy, dx) in dirs {
                    let Some(next) = neighbor(pt, dy, dx) else {
                        continue;
                    };
                    if remaining.remove(&next) {
                        region.insert(next);
                        queue.push_back(next);
                    }
                }
            }
            regions.push(Region { cells: region });
        }
        regions
    }

    /// Each unknown that a known trace points into maps to the segment leaving it.
    /// Both ends of a segment are keys, and both keys hold the same endpoints.
    fn segments(&self) -> HashMap<Point2<usize>, Segment> {
        let mut segments = HashMap::new();
        let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];

        for start in self.get_unknowns() {
            for (dy, dx) in dirs {
                let Some(trace_pt) = neighbor(start, dy, dx) else {
                    continue;
                };
                let Some(Tile::Trace(trace)) = self.tile_at(trace_pt) else {
                    continue;
                };
                if !trace.connects_toward(trace_pt, start) {
                    continue;
                }

                let mut path = vec![trace_pt];
                let mut prev = start;
                let mut current = trace_pt;
                let end = loop {
                    let Tile::Trace(trace) = self.tile_at(current).unwrap() else {
                        panic!("segment left the known traces");
                    };
                    let next = dirs
                        .iter()
                        .filter_map(|&(dy, dx)| neighbor(current, dy, dx))
                        .find(|&next| next != prev && trace.connects_toward(current, next))
                        .expect("known trace has a second connection");
                    match self.tile_at(next) {
                        Some(Tile::Unknown) => break next,
                        Some(Tile::Trace(next_trace))
                            if next_trace.connects_toward(next, current) =>
                        {
                            path.push(next);
                            prev = current;
                            current = next;
                        }
                        _ => panic!("known chain does not end at an unknown"),
                    }
                };
                let (seg_start, seg_end, path) = if (start.x, start.y) <= (end.x, end.y) {
                    (start, end, path)
                } else {
                    let mut path = path;
                    path.reverse();
                    (end, start, path)
                };
                segments.insert(
                    start,
                    Segment {
                        start: seg_start,
                        end: seg_end,
                        len: path.len(),
                        path,
                    },
                );
            }
        }
        segments
    }

    fn pt_solution(&self, pt: Point2<usize>) -> Option<Trace> {
        let top = match pt.y.checked_sub(1).and_then(|y| self.0.get((y, pt.x))) {
            Some(Tile::Trace(trace)) if trace.connects_bottom() => 1,
            Some(Tile::Unknown) => 0,
            _ => -1,
        };
        let right = match self.0.get((pt.y, pt.x + 1)) {
            Some(Tile::Trace(trace)) if trace.connects_left() => 1,
            Some(Tile::Unknown) => 0,
            _ => -1,
        };
        let bottom = match self.0.get((pt.y + 1, pt.x)) {
            Some(Tile::Trace(trace)) if trace.connects_top() => 1,
            Some(Tile::Unknown) => 0,
            _ => -1,
        };
        let left = match pt.x.checked_sub(1).and_then(|x| self.0.get((pt.y, x))) {
            Some(Tile::Trace(trace)) if trace.connects_right() => 1,
            Some(Tile::Unknown) => 0,
            _ => -1,
        };
        let surrounding = [top, right, bottom, left];
        // obstructed on two sides
        if surrounding.into_iter().filter(|s| *s == -1).count() == 2 {
            let solved = match surrounding {
                [-1, -1, _, _] => TopRight,
                [_, -1, -1, _] => BottomRight,
                [_, _, -1, -1] => BottomLeft,
                [-1, _, _, -1] => TopLeft,
                [-1, _, -1, _] => Horizontal,
                [_, -1, _, -1] => Vertical,
                _ => panic!("impossible obstructed state"),
            };
            return Some(solved);
        }
        // connected on two sides
        if surrounding.into_iter().filter(|s| *s == 1).count() == 2 {
            let solved = match surrounding {
                [1, 1, _, _] => BottomLeft,
                [_, 1, 1, _] => TopLeft,
                [_, _, 1, 1] => TopRight,
                [1, _, _, 1] => BottomRight,
                [1, _, 1, _] => Vertical,
                [_, 1, _, 1] => Horizontal,
                _ => panic!("impossible connected state"),
            };
            return Some(solved);
        }
        None
    }
}

static BOARD: LazyLock<Mutex<Option<Board>>> = LazyLock::new(|| Mutex::new(None));

pub struct Day9;

impl Solution for Day9 {
    fn problem1(&mut self) {
        let mut board = get_board();
        let mut unknowns = board.get_unknowns();
        loop {
            let solution = unknowns
                .iter()
                .find_map(|unk| board.pt_solution(*unk).map(|sol| (*unk, sol)));

            match solution {
                Some((pt, sol)) => {
                    // remove the solution from unknowns and mutate the board
                    unknowns.remove(&pt);
                    let tile = board.0.get_mut((pt.y, pt.x)).unwrap();
                    *tile = Tile::Trace(sol);
                }
                None => break,
            }
        }
        let cost = board.cost();
        *BOARD.lock().unwrap() = Some(board);
        println!("{}", cost);
    }

    fn problem2(&mut self) {
        let mut board = BOARD.lock().expect("run problem1 first").take().unwrap();
        let regions = board.unknown_regions();
        let segments = board.segments();
        let solutions: Vec<Vec<RegionSolution>> = regions
            .iter()
            .map(|region| {
                region
                    .solutions(&segments)
                    .into_iter()
                    .filter(|solution| !solution.joins_segment_ends(&segments))
                    .collect()
            })
            .collect();
        assert!(
            solutions.iter().all(|region| !region.is_empty()),
            "every region needs a covering that does not close a local loop"
        );

        let mut endpoints: Vec<Point2<usize>> = segments.keys().copied().collect();
        endpoints.sort_by_key(|pt| (pt.x, pt.y));
        let endpoint_index: HashMap<_, _> = endpoints
            .iter()
            .copied()
            .enumerate()
            .map(|(i, pt)| (pt, i))
            .collect();
        let mut uf = UnionFind::new(endpoints.len());
        for (i, pt) in endpoints.iter().enumerate() {
            let other = segments[pt].other_end(*pt);
            let j = endpoint_index[&other];
            if i < j {
                uf.union(i, j);
            }
        }

        let mut solved = vec![false; regions.len()];
        let mut chosen = vec![0; regions.len()];
        assert!(
            search_loop(&solutions, &endpoint_index, &mut solved, &mut chosen, &uf),
            "no single loop covers every trace"
        );

        for (region_index, solution_index) in chosen.iter().copied().enumerate() {
            for path in &solutions[region_index][solution_index].paths {
                for (i, pt) in path.iter().copied().enumerate() {
                    let a = if i == 0 {
                        known_neighbor(&segments[&pt], pt)
                    } else {
                        path[i - 1]
                    };
                    let b = if i + 1 == path.len() {
                        known_neighbor(&segments[&pt], pt)
                    } else {
                        path[i + 1]
                    };
                    let tile = board.0.get_mut((pt.y, pt.x)).unwrap();
                    *tile = Tile::Trace(trace_between(pt, a, b));
                }
            }
        }

        println!("{}", board.cost());
    }
}
