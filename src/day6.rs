use itertools::Itertools;
use std::collections::{HashMap, HashSet};

struct Graph {
    neighbours: HashMap<usize, Vec<usize>>,
    known_distances: HashMap<usize, HashMap<usize, usize>>,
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
        Self {
            neighbours,
            known_distances: HashMap::new(),
        }
    }

    fn distances(&mut self, source: &usize) -> &HashMap<usize, usize> {
        if !self.known_distances.contains_key(source) {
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
            self.known_distances.insert(*source, distances);
        }
        &self.known_distances[source]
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

fn find_unique_coords_for(
    graph: &mut Graph,
    target: &usize,
    known: &Vec<((usize, usize), usize)>,
) -> Option<(usize, usize)> {
    let distances = graph.distances(target);
    let options = known
        .iter()
        .map(|((x, y), v)| possible_coords_at_distance(*x as i64, *y as i64, distances[v]))
        .reduce(|a, b| a.intersection(&b).copied().collect())
        .unwrap();
    if options.len() == 1 {
        options.iter().next().cloned()
    } else {
        None
    }
}

fn part2(graph: &mut Graph) -> (usize, usize) {
    let mut known = vec![((47, 30), 1), ((29, 59), 2), ((56, 35), 3)];
    let mut done = HashSet::new();
    done.insert(1);
    done.insert(2);
    done.insert(3);
    let to_check = graph.neighbours.keys().cloned().collect_vec();
    loop {
        for v in to_check.iter() {
            if !done.contains(v) {
                let coords = find_unique_coords_for(graph, v, &known);
                match coords {
                    Some(c) => {
                        if v == &2026 {
                            return c;
                        } else {
                            done.insert(*v);
                            known.push((coords.unwrap(), *v));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

fn part1(graph: &mut Graph) -> usize {
    let corner_distances: Vec<HashMap<usize, usize>> = graph
        .corners()
        .iter()
        .map(|&k| graph.distances(&k).clone())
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
    let mut graph = Graph::new(&data);
    println!("Day 6");
    println!("Part 1: {}", part1(&mut graph));
    println!("Part 2: {:?}", part2(&mut graph));
}
