use itertools::Itertools;
use std::collections::HashSet;

#[derive(PartialEq, Eq, Hash, Debug, Copy, Clone)]
enum Color {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
    UNDETERMINED,
}
impl Color {
    fn new(c: &char) -> Self {
        match c {
            'r' => Color::RED,
            'o' => Color::ORANGE,
            'y' => Color::YELLOW,
            'g' => Color::GREEN,
            'b' => Color::BLUE,
            'v' => Color::VIOLET,
            '?' => Color::UNDETERMINED,
            &_ => panic!(),
        }
    }
}
#[derive(Debug)]
struct Barcode {
    codes: Vec<Color>,
}
impl Barcode {
    fn new(line: &str) -> Self {
        Self {
            codes: line.chars().map(|c| Color::new(&c)).collect(),
        }
    }

    fn len(&self) -> usize {
        self.codes.len()
    }

    fn minimum_matching(&self) -> Barcode {
        (1..=self.len())
            .map(|size| self.find_for_size(size))
            .find_or_first(|barcode_for_size| barcode_for_size.is_some())
            .map(|barcode| barcode.unwrap())
            .unwrap()
    }

    fn find_for_size(&self, step_size: usize) -> Option<Barcode> {
        let mut pattern: Vec<Color> = vec![];
        for offset in 0..step_size {
            let kth_position: HashSet<&Color> =
                self.codes.iter().skip(offset).step_by(step_size).collect();
            match Self::get_color(kth_position) {
                Some(color) => {
                    pattern.push(color);
                }
                None => return None,
            }
        }
        Some(Barcode { codes: pattern })
    }

    fn get_color(kth: HashSet<&Color>) -> Option<Color> {
        if kth.len() == 1 || (kth.len() == 2 && kth.contains(&Color::UNDETERMINED)) {
            let color = kth
                .iter()
                .find_or_first(|&c| c != &&Color::UNDETERMINED)
                .map(|color| **color)
                .unwrap_or(Color::RED);
            Some(color)
        } else {
            None
        }
    }
}

fn part2(data: &str) -> usize {
    let no_newlines = data.replace("\n", "");
    let barcode = Barcode::new(&no_newlines);
    barcode.minimum_matching().len()
}
fn part1(data: &str) -> usize {
    let barcodes: Vec<Barcode> = data.lines().map(|line| Barcode::new(line)).collect();
    barcodes
        .iter()
        .map(|b| b.minimum_matching())
        .map(|b| b.len())
        .sum()
}

pub fn solve() {
    let data = std::fs::read_to_string("4.txt").unwrap();
    println!("Day 4");
    println!("Part 1: {}", part1(&data));
    println!("Part 2: {}", part2(&data));
}
