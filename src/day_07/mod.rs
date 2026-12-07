use std::collections::{HashMap, HashSet};

use z3::{SatResult, Solver, ast::Real};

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

fn get_statements() -> Vec<Statement> {
    let input = include_str!("input.txt");

    let res = input
        .lines()
        .map(|l| statement_parser::statement(l).map_err(|e| format!("{}", e)))
        .collect::<Result<_, _>>();

    res.unwrap()
}

fn get_relations() -> HashMap<String, Relation> {
    let statements: Vec<Statement> = get_statements();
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

    // let it be known that z3 was a last resort here
    fn problem2(&mut self) {
        let input = include_str!("input.txt");

        let res = input
            .lines()
            .map(|l| statement_parser::statement(l).map_err(|e| format!("{}", e)))
            .collect::<Result<_, _>>();

        let statements: Vec<Statement> = res.unwrap();

        let solver = Solver::new();

        let var_names: HashSet<String> = statements
            .iter()
            .flat_map(|st| match st {
                Statement::Exact(name, _, _) => vec![name.clone()],
                Statement::Relative(name, _, _, name2) => vec![name.clone(), name2.clone()],
                Statement::Between(name, name2, name3) => {
                    vec![name.clone(), name2.clone(), name3.clone()]
                }
            })
            .collect();
        let vars: HashMap<String, Real> = var_names
            .iter()
            .flat_map(|name| {
                [
                    (format!("{name}_x"), Real::new_const(format!("{name}_x"))),
                    (format!("{name}_y"), Real::new_const(format!("{name}_y"))),
                ]
            })
            .collect();

        let coord = |name: &str| (&vars[&format!("{name}_x")], &vars[&format!("{name}_y")]);
        // Real has no From<i32>. An integer n is the rational n/1.
        let r = |n: i32| Real::from_rational(i64::from(n), 1);

        for st in &statements {
            match st {
                Statement::Exact(name, x, y) => {
                    let (var_x, var_y) = coord(name);
                    solver.assert(&var_x.eq(r(*x)));
                    solver.assert(&var_y.eq(r(*y)));
                }
                Statement::Relative(name, dx, dy, name2) => {
                    let (var_x, var_y) = coord(name);
                    let (var2_x, var2_y) = coord(name2);
                    solver.assert(&var_x.eq(var2_x + r(*dx)));
                    solver.assert(&var_y.eq(var2_y + r(*dy)));
                }
                Statement::Between(name, name2, name3) => {
                    let (var_x, var_y) = coord(name);
                    let (var2_x, var2_y) = coord(name2);
                    let (var3_x, var3_y) = coord(name3);
                    solver.assert((var_x * r(2)).eq(var2_x + var3_x));
                    solver.assert((var_y * r(2)).eq(var2_y + var3_y));
                }
            }
        }

        let (x, y) = coord("X");
        match solver.check() {
            SatResult::Unsat => {
                println!("UNSAT: cannot satisfy every line at once (part 2 is not plain Solver)");
            }
            SatResult::Sat => {
                let coords = solver
                    .get_model()
                    .and_then(|model| {
                        Some((
                            model.eval(x, true)?.approx_f64() as i32,
                            model.eval(y, true)?.approx_f64() as i32,
                        ))
                    })
                    .expect("sat but no model for X");
                println!("{:?}", coords);
            }
            SatResult::Unknown => println!("unknown"),
        }
    }
}
