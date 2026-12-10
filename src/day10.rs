use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

struct Puzzle {
    puzzle: Vec<Vec<char>>,
    distances: HashMap<(i64, i64), i64>,
}
impl Puzzle {
    fn new(data: &str) -> Self {
        let tmp = Puzzle {
            puzzle: data.split("\n").map(|x| x.chars().collect()).collect(),
            distances: HashMap::new(),
        };
        Self {
            puzzle: tmp.puzzle.clone(),
            distances: tmp.all_distances(),
        }
    }

    fn bfs(&self, i: i64, j: i64) -> i64 {
        let mut visited: HashSet<(i64, i64)> = HashSet::new();
        let mut backtrace = HashMap::new();
        let mut to_visit = VecDeque::new();
        to_visit.push_back((i, j));
        while to_visit.len() > 0 {
            let (cx, cy) = to_visit.pop_front().unwrap();
            visited.insert((cx, cy));
            let node: &char = &self.puzzle[cx as usize][cy as usize];
            if node == &'S' {
                let mut steps = 0;
                let mut x = cx;
                let mut y = cy;
                while &self.puzzle[x as usize][y as usize] != &'@' {
                    (x, y) = backtrace[&(x, y)];
                    steps += 1
                }
                return steps;
            } else {
                for (nx, ny) in [(cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)] {
                    if !visited.contains(&(nx, ny))
                        && (&self.puzzle[nx as usize][ny as usize] == &'.'
                            || &self.puzzle[nx as usize][ny as usize] == &'S')
                    {
                        backtrace.insert((nx, ny), (cx, cy));
                        to_visit.push_back((nx, ny));
                    }
                }
            }
        }
        panic!()
    }

    fn find(&self, target: &char) -> Vec<(i64, i64)> {
        let mut positions = vec![];
        for (i, line) in self.puzzle.iter().enumerate() {
            for (j, character) in line.iter().enumerate() {
                if character == target {
                    positions.push((i as i64, j as i64));
                }
            }
        }
        positions
    }

    fn find_robots(&self) -> Vec<(i64, i64)> {
        self.find(&'@')
    }

    fn find_shelters(&self) -> Vec<(i64, i64)> {
        self.find(&'S')
    }

    fn all_distances(&self) -> HashMap<(i64, i64), i64> {
        let mut distances = HashMap::new();
        let mut queue = VecDeque::new();
        for (x, y) in self.find_shelters() {
            distances.insert((x, y), 0);
            queue.push_back((x, y));
        }
        loop {
            if queue.is_empty() {
                return distances;
            } else {
                let (x, y) = queue.pop_front().unwrap();
                for (dx, dy) in deltas() {
                    let (nx, ny) = (x + dx, y + dy);
                    if self.puzzle[nx as usize][ny as usize] != '#'
                        && distances.get(&(nx, ny)) == None
                    {
                        distances.insert((nx, ny), distances[&(x, y)] + 1);
                        queue.push_back((nx, ny));
                    }
                }
            }
        }
    }

    fn cost_from(&self, robots: &Vec<(i64, i64)>) -> i64 {
        robots
            .iter()
            .map(|(key)| self.distances[key])
            .max()
            .unwrap()
    }

    fn get(&self, x: &i64, y: &i64) -> char {
        self.puzzle[*x as usize][*y as usize]
    }
}

fn deltas() -> Vec<(i64, i64)> {
    [(1i64, 0i64), (-1i64, 0i64), (0i64, 1i64), (0i64, -1i64)]
        .iter()
        .cloned()
        .collect()
}

fn solve_part2(puzzle: &Puzzle) -> i64 {
    let robots = puzzle.find_robots();
    let mut seen = HashSet::new();
    // cost is the minimum number of steps to reach the shelter (steps to reach that position + distance of the farthest robot)
    let mut queue = BinaryHeap::from([(-puzzle.cost_from(&robots), 0, robots)]);
    loop {
        if !queue.is_empty() {
            let (cost, steps, robots) = queue.pop().unwrap();
            // already considered this position
            if seen.contains(&robots) {
                continue;
            } else {
                seen.insert(robots.clone());
            }

            // all robots in shelters
            if robots.iter().all(|(x, y)| puzzle.get(x, y) == 'S') {
                return steps;
            }

            // check 1 step in each direction
            for (dx, dy) in deltas() {
                let mut new_robots = vec![];
                for (x, y) in robots.iter() {
                    let (nx, ny) = (x + dx, y + dy);
                    if puzzle.get(&nx, &ny) == '#' {
                        new_robots.push((*x, *y));
                    } else {
                        new_robots.push((nx, ny));
                    }
                }
                queue.push((
                    -(steps + puzzle.cost_from(&new_robots)),
                    steps + 1,
                    new_robots,
                ));
            }
        }
    }
}

fn solve_part1(puzzle: &Puzzle) -> i64 {
    puzzle
        .find_robots()
        .iter()
        .map(|&(i, j)| puzzle.bfs(i, j))
        .sum()
}

fn part2(puzzles: &Vec<Puzzle>) -> i64 {
    puzzles.iter().map(|line| solve_part2(line)).product()
}

fn part1(puzzles: &Vec<Puzzle>) -> i64 {
    puzzles.iter().map(|line| solve_part1(line)).product()
}
pub fn solve() {
    let data = std::fs::read_to_string("10.txt").unwrap();
    let puzzles: Vec<Puzzle> = data
        .split("\n\n")
        .map(|puzzle| Puzzle::new(puzzle))
        .collect();
    println!("Part1: {}", part1(&puzzles));
    println!("Part2: {}", part2(&puzzles));
}
