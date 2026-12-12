use itertools::Itertools;
use regex::Regex;
use std::collections::HashMap;
use z3::Solver;
use z3::ast::Real;

fn ensure_variables<'a>(
    labels: Vec<&str>,
    variables: &'a mut HashMap<String, (Real, Real)>,
) -> Vec<&'a (Real, Real)> {
    for &label in labels.iter() {
        if !variables.contains_key(label) {
            let x = Real::fresh_const(format!("{label}_x").as_str());
            let y = Real::fresh_const(format!("{label}_y").as_str());
            variables.insert(label.to_string(), (x, y));
        }
    }
    labels.iter().map(|&label| &variables[label]).collect()
}

fn get_result(
    solver: &Solver,
    variables: &HashMap<String, (Real, Real)>,
    label: &str,
) -> (u64, u64) {
    let (s_x, s_y) = &variables[label];
    for solution in solver.solutions([s_x, s_y], false).take(1) {
        let solution: Vec<u64> = solution
            .iter()
            .map(Real::as_rational)
            .map(Option::unwrap)
            .map(|x| x.0 as u64)
            .collect();
        let x = solution[0];
        let y = solution[1];
        return (x, y);
    }
    panic!()
}

fn parse_input(data: &str) -> (Solver, HashMap<String, (Real, Real)>) {
    let solver = Solver::new();
    let mut variables = HashMap::new();
    for line in data.lines() {
        if line.contains("is at") {
            let re = Regex::new(r"(?<label>\w+) is at (?<x>\d+),(?<y>\d+)").unwrap();
            let capture = re.captures_iter(line).next().unwrap();
            let label = &capture["label"];
            let x = &capture["x"].parse::<i64>().unwrap();
            let y = &capture["y"].parse::<i64>().unwrap();
            let (v_x, v_y) = ensure_variables(vec![label], &mut variables)
                .first()
                .unwrap();
            solver.assert(v_x.eq(Real::from_rational(*x, 1)));
            solver.assert(v_y.eq(Real::from_rational(*y, 1)));
        } else if line.contains("from") {
            let re =
                Regex::new(r"(?<a>\w+) is (?<dx>[+\-]\d+),(?<dy>[+\-]\d+) from (?<b>\w+)").unwrap();
            let capture = re.captures_iter(line).next().unwrap();
            let a = &capture["a"];
            let dx = &capture["dx"].parse::<i64>().unwrap();
            let dy = &capture["dy"].parse::<i64>().unwrap();
            let b = &capture["b"];
            let ((a_x, a_y), (b_x, b_y)) = ensure_variables(vec![a, b], &mut variables)
                .iter()
                .collect_tuple()
                .unwrap();
            solver.assert(a_x.eq(b_x + Real::from_rational(*dx, 1)));
            solver.assert(a_y.eq(b_y + Real::from_rational(*dy, 1)));
        } else if line.contains("between") {
            let re = Regex::new(r"(?<a>\w+) is between (?<b>\w+) and (?<c>\w+)").unwrap();
            let capture = re.captures_iter(line).next().unwrap();
            let a = &capture["a"];
            let b = &capture["b"];
            let c = &capture["c"];
            let ((a_x, a_y), (b_x, b_y), (c_x, c_y)) =
                ensure_variables(vec![a, b, c], &mut variables)
                    .iter()
                    .collect_tuple()
                    .unwrap();
            solver.assert(a_x.eq(b_x + (c_x - b_x).div(Real::from_rational(2, 1))));
            solver.assert(a_y.eq(b_y + (c_y - b_y).div(Real::from_rational(2, 1))));
        }
    }
    (solver, variables)
}
fn part2(solver: &Solver, variables: &HashMap<String, (Real, Real)>) -> (u64, u64) {
    get_result(solver, variables, "X")
}

fn part1(solver: &Solver, variables: &HashMap<String, (Real, Real)>) -> (u64, u64) {
    get_result(solver, variables, "SHOVEL")
}

pub fn solve() {
    let data = std::fs::read_to_string("7.txt").unwrap();
    let (solver, variables) = parse_input(&data);
    println!("Day 7");
    println!("Part 1: {:?}", part1(&solver, &variables));
    println!("Part 2: {:?}", part2(&solver, &variables));
}
