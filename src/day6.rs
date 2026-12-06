use itertools::Itertools;
use std::collections::{HashMap, HashSet};

struct Graph {
    neighbours: HashMap<usize, Vec<usize>>,
}
impl Graph {
    fn new(data: &str) -> Self {
        let mut neighbours = HashMap::new();
        for line in data.lines() {
            let (src, dst) = line.split("-").collect_tuple().unwrap();
            let source: usize = src.parse().unwrap();
            let dests: Vec<usize> = dst.split(",").map(|x| x.parse().unwrap()).collect_vec();
            if !neighbours.contains_key(&source) {
                neighbours.insert(source, vec![]);
            }
            neighbours
                .get_mut(&source)
                .unwrap()
                .extend(dests.iter().copied());
            for other in dests {
                if !neighbours.contains_key(&other) {
                    neighbours.insert(other, vec![]);
                }
                neighbours.get_mut(&other).unwrap().push(source);
            }
        }
        Self { neighbours }
    }

    fn distances(&self, source: &usize) -> HashMap<usize, usize> {
        // bellman-ford
        let mut distances = HashMap::new();
        distances.insert(*source, 0);
        let mut changes = true;
        for _ in 0..self.neighbours.len() {
            if !changes {
                break;
            }
            changes = false;
            for (v, us) in self.neighbours.iter() {
                for u in us {
                    if distances.contains_key(u) {
                        if !distances.contains_key(v) || distances[u] + 1 < distances[v] {
                            distances.insert(*v, distances[u] + 1);
                            changes = true;
                        }
                    }
                }
            }
        }
        distances
    }

    fn corners(&self) -> Vec<usize> {
        self.neighbours
            .iter()
            .filter(|(_, connections)| connections.len() == 2)
            .map(|(k, _)| *k)
            .collect()
    }
}

fn possible_coords_at_distance(x: i64, y: i64, distance: usize) -> HashSet<(usize, usize)> {
    let mut result = HashSet::new();
    let d = distance as i64;
    for dx in -d..=d {
        for dy in -d..=d {
            if dx.abs() + dy.abs() == d {
                if x + dx >= 0 && y + dy >= 0 {
                    result.insert(((x + dx) as usize, (y + dy) as usize));
                }
            }
        }
    }
    result
}
fn part2(graph: &Graph) -> Vec<(usize, usize)> {
    let target = 2026;
    let distances = graph.distances(&target);
    let a = possible_coords_at_distance(47, 30, distances[&1]);
    let b = possible_coords_at_distance(29, 59, distances[&2]);
    let c = possible_coords_at_distance(56, 35, distances[&3]);
    let ab: HashSet<(usize, usize)> = a.intersection(&b).cloned().collect();
    let abc = ab.intersection(&c);
    abc.cloned().collect()
}
fn part1(graph: &Graph) -> usize {
    let corner_distances: Vec<HashMap<usize, usize>> = graph
        .corners()
        .iter()
        .map(|&k| graph.distances(&k))
        .collect();
    for v in graph.neighbours.keys() {
        let middle = corner_distances
            .iter()
            .map(|distances| distances.get(&v).unwrap())
            .unique()
            .count()
            == 1;
        if middle {
            return *v;
        }
    }
    panic!()
}
pub fn solve() {
    let data = std::fs::read_to_string("6.txt").unwrap();
    let graph = Graph::new(&data);
    println!("{}", part1(&graph));
    // yeah, I'm too lazy to make some weird complicated corner matching, just try all solutions
    println!("{:?}", part2(&graph));
}
