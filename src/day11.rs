use itertools::Itertools;
use regex::Regex;

struct Equation {
    value: i64,
    flip: bool,
}

impl Equation {
    fn new(line: &str) -> Self {
        let flip = line.contains("- acc");
        let re = Regex::new(r"(?<value>-?\d+)").unwrap();
        let capture = re.captures_iter(line).next().unwrap();
        let value = capture["value"].parse::<i64>().unwrap();
        Self { value, flip }
    }

    fn eval(&self, seed: i64) -> i64 {
        if self.flip {
            self.value - seed
        } else {
            seed + self.value
        }
    }

    fn inv_eval(&self, result: i64) -> i64 {
        if self.flip {
            self.value - result
        } else {
            result - self.value
        }
    }

    fn inv_eval_range(&self, range: &ClosedRange) -> ClosedRange {
        let a = self.inv_eval(range.from);
        let b = self.inv_eval(range.to);
        let left = a.min(b);
        let right = a.max(b);
        ClosedRange {
            from: left,
            to: right,
        }
    }
}
enum Relation {
    GT,
    LT,
    GE,
    LE,
}
impl Relation {
    fn new(data: &str) -> Self {
        if data.contains('<') {
            Relation::LT
        } else {
            Relation::GT
        }
    }
    fn opposite(&self) -> Relation {
        match self {
            Relation::GT => Relation::LE,
            Relation::LT => Relation::GE,
            Relation::GE => Relation::LT,
            Relation::LE => Relation::GT,
        }
    }

    fn check(&self, a: i64, b: i64) -> bool {
        match self {
            Relation::GT => a > b,
            Relation::LT => a < b,
            Relation::GE => a >= b,
            Relation::LE => a <= b,
        }
    }

    fn delta(&self) -> i64 {
        match self {
            Relation::GT => 1,
            Relation::LT => 1,
            Relation::GE => 0,
            Relation::LE => 0,
        }
    }
}
struct Condition {
    value: i64,
    relation: Relation,
}
impl Condition {
    fn new(data: &str) -> Self {
        let relation = Relation::new(data);
        let value = data.split(" ").last().unwrap().parse::<i64>().unwrap();
        Self { value, relation }
    }
    fn eval(&self, seed: i64) -> bool {
        self.relation.check(seed, self.value)
    }

    fn opposite(&self) -> Condition {
        Condition {
            value: self.value,
            relation: self.relation.opposite(),
        }
    }

    fn range_fit(&self, range: &ClosedRange) -> Option<ClosedRange> {
        let range_left = self.eval(range.from);
        let range_right = self.eval(range.to);
        if range_left && range_right {
            // whole range fits
            // [5,10] if acc > 0
            Some(*range)
        } else if !range_left && !range_right {
            // nothing fits
            // [0,10] if acc > 10
            None
        } else {
            // split
            // [0,10] if acc > 5
            if !range_left {
                // left outside of range
                // [10,20] if acc > 15 gives [16,20]
                Some(ClosedRange {
                    from: self.value + self.relation.delta(),
                    to: range.to,
                })
            } else {
                // right outside of range
                // // [10,20] if acc < 15 gives [10,14]
                Some(ClosedRange {
                    from: range.from,
                    to: self.value - self.relation.delta(),
                })
            }
        }
    }
}

#[derive(Copy, Clone, Debug)]
struct ClosedRange {
    from: i64,
    to: i64,
}
impl ClosedRange {
    fn overlaps(&self, other: &ClosedRange) -> bool {
        // [0,5] and [6,10] overlaps +-1 on the check
        (self.from >= other.from - 1 && self.from <= self.to + 1)
            || (self.to >= other.from - 1 && self.to <= other.to + 1)
    }

    fn join(&self, other: &ClosedRange) -> ClosedRange {
        let left = self.from.min(other.from);
        let right = self.to.max(other.to);
        ClosedRange {
            from: left,
            to: right,
        }
    }

    fn size(&self) -> i64 {
        self.to - self.from + 1
    }
}
struct ConditionalEquation {
    equation: Equation,
    condition: Option<Condition>,
}

impl ConditionalEquation {
    fn new(line: &str) -> Self {
        if line.contains("if") {
            let (eq, cond) = line.split(" if ").collect_tuple().unwrap();
            Self {
                equation: Equation::new(eq),
                condition: Some(Condition::new(cond)),
            }
        } else {
            Self {
                equation: Equation::new(line),
                condition: None,
            }
        }
    }

    fn eval(&self, seed: i64) -> i64 {
        match &self.condition {
            Some(range) => {
                if range.eval(seed) {
                    self.equation.eval(seed)
                } else {
                    seed
                }
            }
            None => self.equation.eval(seed),
        }
    }

    fn find(&self, range: &ClosedRange) -> Vec<ClosedRange> {
        let inv_range = self.equation.inv_eval_range(range);
        match &self.condition {
            Some(condition) => {
                let for_false = condition.range_fit(&inv_range);
                let for_true = condition.opposite().range_fit(range);
                for_false.iter().chain(for_true.iter()).cloned().collect()
            }
            None => vec![inv_range],
        }
    }
}
struct Equations {
    equations: Vec<ConditionalEquation>,
}

impl Equations {
    fn new(data: &str) -> Self {
        let equations = data
            .lines()
            .map(|line| ConditionalEquation::new(line))
            .collect();
        Self { equations }
    }

    fn propagate(&self, seed: i64) -> i64 {
        let mut current = seed;
        for eq in &self.equations {
            current = eq.eval(current);
        }
        current
    }

    fn find(&self, seed: i64) -> i64 {
        let mut current = vec![];
        current.push(ClosedRange {
            from: seed,
            to: seed,
        });
        for equation in self.equations.iter().rev() {
            let mut next_round = vec![];
            for seed_to_check in current {
                let new_ones = equation.find(&seed_to_check);
                next_round.extend(new_ones);
            }
            current = compress_ranges(next_round);
        }
        current.iter().map(|x| x.size()).sum()
    }
}

fn compress_ranges(ranges: Vec<ClosedRange>) -> Vec<ClosedRange> {
    let sorted: Vec<ClosedRange> = ranges.iter().sorted_by_key(|x| x.from).cloned().collect();
    let mut result = vec![];
    let mut current = sorted[0];
    for r in sorted.iter().skip(1) {
        if current.overlaps(r) {
            current = current.join(r);
        } else {
            result.push(current);
            current = *r;
        }
    }
    result.push(current);
    result
}

fn part2(equations: &Equations) -> i64 {
    equations.find(2026)
}

fn part1(equations: &Equations) -> i64 {
    equations.propagate(2026)
}
pub fn solve() {
    let data = std::fs::read_to_string("11.txt").unwrap();
    let equations = Equations::new(&data);
    println!("Day 11");
    println!("Part 1: {}", part1(&equations));
    println!("Part 2: {}", part2(&equations));
}
