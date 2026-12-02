use itertools::Itertools;
use std::cmp::Ordering;

#[derive(Copy, Clone)]
struct Color {
    label: char,
    index: usize,
    order: usize,
}

struct Moves {
    moves: Vec<Color>,
}

impl Moves {
    fn new(data: &str) -> Self {
        Self {
            moves: data.chars().map(|c| Color::new(&c)).collect(),
        }
    }
    fn steps(&self) -> usize {
        self.moves
            .iter()
            .tuple_windows()
            .map(|(a, b)| a.distance(b))
            .sum()
    }
}
impl Color {
    fn new(label: &char) -> Self {
        let index = match label {
            &'r' => 0,
            &'o' => 1,
            &'y' => 2,
            &'g' => 3,
            &'b' => 4,
            &'v' => 5,
            &_ => panic!(),
        };
        let order = match label {
            &'r' => 0,
            &'v' => 1,
            &'b' => 2,
            &'g' => 3,
            &'y' => 4,
            &'o' => 5,
            &_ => panic!(),
        };
        Self {
            label: *label,
            index,
            order,
        }
    }
    fn distance(&self, another: &Color) -> usize {
        let steps = (6 + another.index - self.index) % 6;
        if steps == 0 {
            return 6;
        }
        steps
    }
}

impl Eq for Color {}

impl PartialEq<Self> for Color {
    fn eq(&self, other: &Self) -> bool {
        self.order.eq(&other.order)
    }
}

impl PartialOrd<Self> for Color {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.order.partial_cmp(&other.order)
    }
}

impl Ord for Color {
    fn cmp(&self, other: &Self) -> Ordering {
        self.order.cmp(&other.order)
    }
}

fn part2(moves: &Moves) -> usize {
    let sorted = moves.moves.iter().sorted().map(|x| *x).collect();
    let sorted_moves = Moves { moves: sorted };
    sorted_moves.steps()
}
fn part1(moves: &Moves) -> usize {
    moves.steps()
}
pub fn solve() {
    let data = std::fs::read_to_string("2.txt").unwrap();
    let mut full_input = "r".to_owned();
    full_input.push_str(&data);
    let moves = Moves::new(&full_input);
    println!("{}", part1(&moves));
    println!("{}", part2(&moves));
}
