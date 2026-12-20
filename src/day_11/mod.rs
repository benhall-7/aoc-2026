use tinyvec::ArrayVec;

use crate::Solution;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add(i64),
    SubFrom(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cmp {
    Lt(i64),
    Gt(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instr {
    op: Op,
    cond: Option<Cmp>,
}

peg::parser! {
    grammar program_parser() for str {
        rule num() -> i64
            = n:$(['0'..='9']+) {? n.parse().or(Err("i64")) }

        rule signed() -> i64
            = sign:['+' | '-']? n:num() { if sign == Some('-') { -n } else { n } }

        rule add() -> Op
            = "acc = acc + " n:signed() { Op::Add(n) }

        rule sub_from() -> Op
            = "acc = " n:signed() " - acc" { Op::SubFrom(n) }

        rule op() -> Op
            = o:add() { o }
            / o:sub_from() { o }

        rule cond() -> Cmp
            = " if acc < " n:signed() { Cmp::Lt(n) }
            / " if acc > " n:signed() { Cmp::Gt(n) }

        pub rule instr() -> Instr
            = op:op() cond:cond()? { Instr { op, cond } }
    }
}

impl Instr {
    fn compute(self, acc: i64) -> i64 {
        match self {
            Instr {
                op: Op::Add(add),
                cond: Some(Cmp::Gt(gt)),
            } => {
                if acc > gt {
                    acc + add
                } else {
                    acc
                }
            }
            Instr {
                op: Op::Add(add),
                cond: Some(Cmp::Lt(lt)),
            } => {
                if acc < lt {
                    acc + add
                } else {
                    acc
                }
            }
            Instr {
                op: Op::Add(add),
                cond: None,
            } => acc + add,
            Instr {
                op: Op::SubFrom(sub),
                cond: Some(Cmp::Gt(gt)),
            } => {
                if acc > gt {
                    sub - acc
                } else {
                    acc
                }
            }
            Instr {
                op: Op::SubFrom(sub),
                cond: Some(Cmp::Lt(lt)),
            } => {
                if acc < lt {
                    sub - acc
                } else {
                    acc
                }
            }
            Instr {
                op: Op::SubFrom(sub),
                cond: None,
            } => sub - acc,
        }
    }

    fn invert_op(self, range: Range<i64>) -> Range<i64> {
        match self.op {
            Op::Add(add) => (range.start - add)..(range.end - add),
            Op::SubFrom(sub) => (sub - range.end + 1)..(sub - range.start + 1),
        }
    }

    fn inverse_range(self, range: Range<i64>) -> ArrayVec<[Range<i64>; 2]> {
        let mut ranges = ArrayVec::new();
        match self.cond {
            Some(Cmp::Gt(gt)) => {
                let stayed = range.start..range.end.min(gt + 1);
                if stayed.start < stayed.end {
                    ranges.push(stayed);
                }
                let inverted = self.invert_op(range);
                let ran = inverted.start.max(gt + 1)..inverted.end;
                if ran.start < ran.end {
                    ranges.push(ran);
                }
            }
            Some(Cmp::Lt(lt)) => {
                let stayed = range.start.max(lt)..range.end;
                if stayed.start < stayed.end {
                    ranges.push(stayed);
                }
                let inverted = self.invert_op(range);
                let ran = inverted.start..inverted.end.min(lt);
                if ran.start < ran.end {
                    ranges.push(ran);
                }
            }
            None => ranges.push(self.invert_op(range)),
        }
        ranges
    }
}

fn merge_ranges(mut ranges: Vec<Range<i64>>) -> Vec<Range<i64>> {
    ranges.sort_unstable_by_key(|range| range.start);
    let mut merged: Vec<Range<i64>> = Vec::new();
    for range in ranges {
        if range.start >= range.end {
            continue;
        }
        if let Some(last) = merged.last_mut()
            && range.start <= last.end
        {
            last.end = last.end.max(range.end);
        } else {
            merged.push(range);
        }
    }
    merged
}

fn get_program() -> Vec<Instr> {
    include_str!("input.txt")
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| program_parser::instr(line).unwrap())
        .collect()
}

pub struct Day11;

impl Solution for Day11 {
    fn problem1(&mut self) {
        let program = get_program();
        let solution = program.iter().fold(2026, |acc, instr| instr.compute(acc));
        println!("{}", solution);
    }

    fn problem2(&mut self) {
        let mut program = get_program();
        program.reverse();
        let ranges = program.iter().fold(vec![2026..2027], |ranges, instr| {
            merge_ranges(
                ranges
                    .iter()
                    .flat_map(|range| instr.inverse_range(range.clone()))
                    .collect(),
            )
        });
        let count: i64 = ranges.iter().map(|range| range.end - range.start).sum();
        println!("{}", count);
    }
}
