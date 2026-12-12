use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::ops::Div;

#[derive(Hash, Eq, PartialEq, Debug, Copy, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn deltas(&self) -> (i64, i64) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    fn apply(&self, (x, y): &(i64, i64)) -> (i64, i64) {
        let (dx, dy) = self.deltas();
        (x + dx, y + dy)
    }
}
struct Node {
    label: char,
}
struct Graph {
    nodes: HashMap<(i64, i64), Node>,
}

impl Graph {
    fn new(data: &str) -> Self {
        let mut nodes = HashMap::new();
        for (y, line) in data.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                nodes.insert((x as i64, y as i64), Node { label: c });
            }
        }
        Self { nodes }
    }

    fn entry_points(&self) -> HashMap<(i64, i64), Direction> {
        let width = self.nodes.keys().map(|(x, _)| x).max().unwrap();
        let height = self.nodes.keys().map(|(_, y)| y).max().unwrap();
        let mid_w = width.div(2);
        let mid_h = height.div(2);
        HashMap::from_iter(vec![
            ((0, mid_h), Direction::Left),
            ((*width, mid_h), Direction::Right),
            ((mid_w, 0), Direction::Up),
            ((mid_w, *height), Direction::Down),
        ])
    }
}
struct Room {
    label: char,
    simple: Graph,
    recursive: Graph,
}

impl Room {
    fn new(data: &str) -> Self {
        let (label, recursive, simple) = data.split("\n\n").collect_tuple().unwrap();
        let label = label
            .split('"')
            .skip(1)
            .next()
            .unwrap()
            .chars()
            .next()
            .unwrap();
        let recursive = Graph::new(recursive);
        let simple = Graph::new(simple);
        Self {
            label,
            simple,
            recursive,
        }
    }

    fn bfs(
        &self,
        graph: &Graph,
        start: &(i64, i64),
        from: &Direction,
        entry: &HashMap<(i64, i64), Direction>,
        weights: &HashMap<char, HashMap<(Direction, Direction), i64>>,
    ) -> Vec<(Direction, i64)> {
        let mut seen = HashSet::new();
        let mut to_check = vec![(*start, *from, 0)];
        let mut result = vec![];
        loop {
            if to_check.is_empty() {
                break;
            }
            let (current, current_from, steps) = to_check.pop().unwrap();
            seen.insert(current);
            let current_node_weights = &weights[&graph.nodes[&current].label];
            if entry.contains_key(&current) {
                let to = entry[&current];
                if from != &to {
                    // we need to add the weight of "exiting" that tile!
                    let exit_weight = current_node_weights[&(current_from, to)];
                    result.push((to, steps + exit_weight));
                }
            }
            for direction in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ]
            .iter()
            {
                // if there is actually path from current node in this direction at all
                if current_node_weights.contains_key(&(current_from, *direction)) {
                    let (nx, ny) = direction.apply(&current);
                    if graph.nodes.contains_key(&(nx, ny))
                        && weights.contains_key(&graph.nodes[&(nx, ny)].label)
                    // not oob or blocked
                    {
                        if !seen.contains(&(nx, ny)) {
                            let weight = current_node_weights[&(current_from, *direction)];
                            // from perspective of another block we're coming from the opposite side!
                            to_check.push(((nx, ny), direction.opposite(), steps + weight));
                        }
                    }
                }
            }
        }
        result
    }

    fn weights(
        &self,
        graph: &Graph,
        current_weights: &HashMap<char, HashMap<(Direction, Direction), i64>>,
    ) -> HashMap<(Direction, Direction), i64> {
        let mut weights = HashMap::new();
        let entry = graph.entry_points();
        for (start, from) in entry.iter() {
            let start_label = graph.nodes[start].label;
            if current_weights.contains_key(&start_label) {
                let partial = self.bfs(graph, start, from, &entry, &current_weights);
                for (to, weight) in partial {
                    weights.insert((*from, to), weight);
                }
            }
        }
        weights
    }

    fn simple_weights(&self) -> HashMap<(Direction, Direction), i64> {
        // weight 1 in any direction from '.'
        let current_weights = HashMap::from_iter(vec![(
            '.',
            HashMap::from_iter(
                vec![
                    Direction::Up,
                    Direction::Down,
                    Direction::Left,
                    Direction::Right,
                ]
                .iter()
                .cartesian_product(vec![
                    Direction::Up,
                    Direction::Down,
                    Direction::Left,
                    Direction::Right,
                ])
                .map(|(&a, b)| ((a, b), 1)),
            ),
        )]);
        self.weights(&self.simple, &current_weights)
    }

    fn upscale_weights(
        &self,
        current_weights: &HashMap<char, HashMap<(Direction, Direction), i64>>,
    ) -> HashMap<(Direction, Direction), i64> {
        self.weights(&self.recursive, &current_weights)
    }
}

struct Rooms {
    rooms: HashMap<char, Room>,
}

impl Rooms {
    fn new(data: &str) -> Self {
        Self {
            rooms: data
                .split("\n\n\n")
                .map(|room| Room::new(room))
                .map(|room| (room.label.clone(), room))
                .collect(),
        }
    }

    fn simple_weights(&self) -> HashMap<char, HashMap<(Direction, Direction), i64>> {
        self.rooms
            .iter()
            .map(|(&label, room)| (label, room.simple_weights()))
            .collect()
    }

    fn upscale_weights(
        &self,
        previous: &HashMap<char, HashMap<(Direction, Direction), i64>>,
    ) -> HashMap<char, HashMap<(Direction, Direction), i64>> {
        self.rooms
            .iter()
            .map(|(&label, room)| (label, room.upscale_weights(previous)))
            .collect()
    }
}

fn part1(rooms: &Rooms) -> i64 {
    let mut current_weights = rooms.simple_weights();
    for _depth in 0..9 {
        current_weights = rooms.upscale_weights(&current_weights);
    }
    // -1 because we start inside the first tile, so no cost of entering it
    current_weights[&'T'][&(Direction::Left, Direction::Right)] - 1
}

pub fn solve() {
    let data = std::fs::read_to_string("12.txt").unwrap();
    let rooms = Rooms::new(&data);
    println!("Day 12");
    println!("Part 1: {}", part1(&rooms));
}
