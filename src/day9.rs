use itertools::Itertools;
use std::collections::{HashMap, HashSet};

#[derive(PartialEq, Eq, Hash, Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    fn shift(&self) -> (i64, i64) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }
}
#[derive(PartialEq, Eq, Hash, Copy, Clone, Debug)]
enum Wire {
    _F,          //F
    _7,          // 7
    _L,          // L
    _J,          // J
    _I,          // |
    __,          // -
    Damaged,     // .
    Obstruction, // #
}
impl Wire {
    fn new(c: &char) -> Self {
        match c {
            'F' => Wire::_F,
            '7' => Wire::_7,
            'L' => Wire::_L,
            'J' => Wire::_J,
            '|' => Wire::_I,
            '-' => Wire::__,
            '.' => Wire::Damaged,
            '#' => Wire::Obstruction,
            wtf => panic!("Unexpected {}", wtf),
        }
    }
    fn to_char(&self) -> char {
        match self {
            Wire::_F => 'F',
            Wire::_7 => '7',
            Wire::_L => 'L',
            Wire::_J => 'J',
            Wire::_I => '|',
            Wire::__ => '-',
            Wire::Damaged => '.',
            Wire::Obstruction => '#',
        }
    }

    fn value(&self) -> i64 {
        match self {
            Wire::_I => 2,
            Wire::__ => 3,
            Wire::_F => 5,
            Wire::_7 => 7,
            Wire::_L => 11,
            Wire::_J => 13,
            Wire::Damaged => 0,
            Wire::Obstruction => 0,
        }
    }

    fn connection(&self) -> HashSet<Direction> {
        match self {
            Wire::_F => HashSet::from([Direction::Down, Direction::Right]),
            Wire::_7 => HashSet::from([Direction::Down, Direction::Left]),
            Wire::_L => HashSet::from([Direction::Up, Direction::Right]),
            Wire::_J => HashSet::from([Direction::Up, Direction::Left]),
            Wire::_I => HashSet::from([Direction::Up, Direction::Down]),
            Wire::__ => HashSet::from([Direction::Left, Direction::Right]),
            Wire::Damaged => HashSet::from([
                Direction::Left,
                Direction::Right,
                Direction::Up,
                Direction::Down,
            ]),
            Wire::Obstruction => HashSet::new(),
        }
    }

    fn can_connect_to(&self, direction: &Direction) -> bool {
        self.connection().contains(&direction)
    }
}

#[derive(Clone)]
struct Graph {
    nodes: HashMap<(i64, i64), Wire>,
    width: i64,
    height: i64,
}

impl Graph {
    fn new(data: &str) -> Self {
        let mut nodes = HashMap::new();
        let height = data.lines().count() as i64;
        let width = data.lines().next().unwrap().len() as i64;
        for (row, line) in data.lines().enumerate() {
            for (col, c) in line.trim().chars().enumerate() {
                nodes.insert((row as i64, col as i64), Wire::new(&c));
            }
        }

        Self {
            nodes,
            width,
            height,
        }
    }

    fn check(&self, option: &Wire, i: i64, j: i64) -> bool {
        // check in all directions -> if one of our valid directions, confirm neighbor connects
        // if our invalid direction, make sure neighbor does not connect
        let valid_directions = option.connection();
        for direction in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            let (dx, dy) = direction.shift();
            let neighbour_key = (i + dy, j + dx);
            let neighbour = self.nodes.get(&neighbour_key);
            if valid_directions.contains(&direction) {
                let valid = neighbour
                    .map(|neighbour| neighbour.can_connect_to(&direction.opposite()))
                    .unwrap_or(false);
                if valid == false {
                    return false;
                }
            } else {
                let invalid = neighbour
                    .filter(|&n| n != &Wire::Damaged)
                    .map(|neighbour| neighbour.can_connect_to(&direction.opposite()))
                    .unwrap_or(false);
                if invalid {
                    return false;
                }
            }
        }
        true
    }

    fn find_possible(&self, i: i64, j: i64) -> Vec<Wire> {
        let mut possible = vec![];
        for option in [Wire::_F, Wire::_L, Wire::_J, Wire::_7, Wire::__, Wire::_I] {
            if self.check(&option, i, j) {
                possible.push(option);
            }
        }
        possible
    }

    fn place_all_unique(&mut self) -> Vec<(i64, i64)> {
        let mut all_placed = vec![];
        let mut to_visit = (0..self.height)
            .map(|i| (0..self.width).map(move |j| (i, j)))
            .flatten()
            .collect();
        loop {
            let placed = self.place_unique(&to_visit);
            if placed.is_empty() {
                break;
            }
            to_visit = placed
                .iter()
                .map(|(i, j)| {
                    [
                        (i - 1, j + 0),
                        (i + 1, j + 0),
                        (i + 0, j - 1),
                        (i + 0, j + 1),
                    ]
                })
                .flatten()
                .unique()
                .filter(|key| self.nodes.contains_key(key))
                .collect();
            all_placed.extend(placed);
        }
        all_placed
    }

    fn place_unique(&mut self, to_check: &Vec<(i64, i64)>) -> Vec<(i64, i64)> {
        let mut placed = vec![];
        for &(i, j) in to_check {
            if self.nodes[&(i, j)] == Wire::Damaged {
                let possible = self.find_possible(i, j);
                if possible.len() == 1 {
                    placed.push((i, j));
                    self.nodes.insert((i, j), possible[0]);
                }
            }
        }
        placed
    }

    fn score(&self) -> i64 {
        let mut total = 0;
        for i in 0..self.height {
            for j in 0..self.width {
                let multiplier = (i + 1) + (1000 * j);
                total += multiplier * self.nodes[&(i, j)].value();
            }
        }
        total
    }

    fn to_string(&self) -> String {
        let mut result: Vec<String> = vec![];
        for i in 0..self.height {
            let mut row = vec![];
            for j in 0..self.width {
                row.push(self.nodes[&(i, j)].to_char());
            }
            result.push(row.iter().collect());
        }
        result.join("\n")
    }

    fn is_complete(&self) -> bool {
        !self.nodes.iter().any(|(key, wire)| wire == &Wire::Damaged)
    }
}

fn part1(graph: &mut Graph) -> i64 {
    graph.place_all_unique();
    graph.score()
}

fn has_no_short_cycles(graph: &Graph, seeds: &Vec<(i64, i64)>) -> bool {
    let mut seen = HashSet::new();
    let mut to_check = seeds.clone();
    loop {
        if to_check.is_empty() {
            return true;
        } else {
            let current = to_check.pop().unwrap();
            if !seen.contains(&current) {
                seen.insert(current);
                let wire = graph.nodes.get(&current).unwrap();
                let mut complete_neighbors = 0;
                for direction in wire.connection() {
                    let (i, j) = current;
                    let (dx, dy) = direction.shift();
                    let neighbour_key = (i + dy, j + dx);
                    let neighbour = graph.nodes.get(&neighbour_key).unwrap();
                    if seen.contains(&neighbour_key) {
                        complete_neighbors += 1;
                    }
                    if !seen.contains(&neighbour_key)
                        && neighbour != &Wire::Damaged
                        && neighbour != &Wire::Obstruction
                    {
                        to_check.push(neighbour_key);
                    }
                }
                if complete_neighbors == 2 {
                    // cycle, make sure it's actually long enough, there is 580 #
                    if seen.len() < 140 * 140 - 580 {
                        return false;
                    } else {
                        return true;
                    }
                }
            }
        }
    }
}

fn is_valid_move(graph: &Graph, (x, y): (i64, i64), test_move: &Wire) -> bool {
    let mut graph_copy = graph.clone();
    graph_copy.nodes.insert((x, y), *test_move);
    let mut placed = graph_copy.place_all_unique();
    placed.push((x, y));
    has_no_short_cycles(&graph_copy, &placed)
}

fn part2(graph: &mut Graph) -> i64 {
    // find empty cell
    // if just one option then use that option
    // if more options then:
    // - clone the graph
    // - set one option
    // - propagate using place_all_unique()
    // - bfs from the guessed location and check for cycles
    // - if cycle but we're not done, then this is wrong
    graph.place_all_unique();
    loop {
        let to_check: Vec<(i64, i64)> = graph
            .nodes
            .iter()
            .filter(|&(_, wire)| wire == &Wire::Damaged)
            .map(|(key, _)| *key)
            .collect();
        println!("{}", to_check.len());
        if to_check.is_empty() {
            return graph.score();
        }
        for (x, y) in to_check {
            if graph.nodes[&(x, y)] == Wire::Damaged {
                let possible_moves = graph.find_possible(x, y);
                if possible_moves.len() == 1 {
                    graph.nodes.insert((x, y), possible_moves[0]);
                    graph.place_all_unique();
                } else {
                    let valid: Vec<&Wire> = possible_moves
                        .iter()
                        .filter(|wire| is_valid_move(graph, (x, y), wire))
                        .collect();
                    if valid.len() == 1 {
                        graph.nodes.insert((x, y), *valid[0]);
                        graph.place_all_unique();
                    }
                }
            }
        }
    }
}

pub fn solve() {
    let data = std::fs::read_to_string("9.txt").unwrap();
    let mut graph = Graph::new(&data);
    println!("Part1: {}", part1(&mut graph));
    println!("Part2: {}", part2(&mut graph));
}
