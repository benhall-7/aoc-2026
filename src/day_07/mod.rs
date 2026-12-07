use std::collections::HashMap;

use crate::Solution;

#[derive(Debug, Clone, PartialEq)]
enum Statement {
    Exact(String, i32, i32),
    Relative(String, i32, i32, String),
    Between(String, String, String),
}

#[derive(Debug, Clone, PartialEq)]
enum Relation {
    Exact(i32, i32),
    Relative(i32, i32, String),
    Between(String, String),
}

peg::parser! {
    grammar statement_parser() for str {
        rule num() -> i32
            = n:$(['0'..='9']+) {? n.parse().or(Err("i32")) }

        rule signed() -> i32
            = sign:['+' | '-']? n:num() { if sign == Some('-') { -n } else { n } }

        rule word() -> String
            = w:['a'..='z' | 'A'..='Z']+ { String::from_iter(w.iter().map(|c| *c)) }

        rule exact() -> Statement
            = v1:word() " is at " n1:signed() "," n2:signed() { Statement::Exact(v1, n1, n2) }

        rule relative() -> Statement
            = v1:word() " is " n1:signed() "," n2:signed() " from " v2:word() { Statement::Relative(v1, n1, n2, v2) }

        rule between() -> Statement
            = v1:word() " is between " v2:word() " and " v3:word() { Statement::Between(v1, v2, v3) }

        pub rule statement() -> Statement
            = s:exact() { s }
            / s:relative() { s }
            / s:between() { s }
    }
}

fn get_relations() -> HashMap<String, Relation> {
    let input = include_str!("input.txt");

    let res = input
        .lines()
        .map(|l| statement_parser::statement(l).map_err(|e| format!("{}", e)))
        .collect::<Result<_, _>>();

    let statements: Vec<Statement> = res.unwrap();
    statements
        .into_iter()
        .map(|st| match st {
            Statement::Exact(v, x, y) => (v, Relation::Exact(x, y)),
            Statement::Relative(v1, x, y, v2) => (v1, Relation::Relative(x, y, v2)),
            Statement::Between(v1, v2, v3) => (v1, Relation::Between(v2, v3)),
        })
        .collect()
}

// linear traversal
fn location_of(label: &str, graph: &HashMap<String, Relation>) -> (i32, i32) {
    match graph.get(label).unwrap() {
        Relation::Exact(x, y) => (*x, *y),
        Relation::Relative(dx, dy, b) => {
            let (bx, by) = location_of(&b, graph);
            (dx + bx, dy + by)
        }
        Relation::Between(b, c) => {
            let (bx, by) = location_of(b, graph);
            let (cx, cy) = location_of(c, graph);
            ((bx + cx) / 2, (by + cy) / 2)
        }
    }
}

pub struct Day7;

impl Solution for Day7 {
    fn problem1(&mut self) {
        let relations = get_relations();
        println!("{:?}", location_of("SHOVEL", &relations))
    }

    fn problem2(&mut self) {}
}
