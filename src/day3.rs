#[derive(PartialEq, Debug)]
enum Tile {
    Empty,
    Tree,
}
impl Tile {
    fn new(c: &char) -> Self {
        match c {
            '.' => Tile::Empty,
            '#' => Tile::Tree,
            &_ => panic!(),
        }
    }
}
struct Map {
    grid: Vec<Vec<Tile>>,
}

impl Map {
    fn new(data: &str) -> Self {
        Self {
            grid: data
                .lines()
                .map(|line| line.chars().map(|c| Tile::new(&c)).collect())
                .collect(),
        }
    }
    fn rows(&self) -> usize {
        self.grid.len()
    }
    fn columns(&self) -> usize {
        self.grid[0].len()
    }
    fn find_fixed_squares_from(&self, i: usize, j: usize) -> usize {
        let mut total = 0;
        if self.grid[i][j] == Tile::Tree {
            let max_delta = (self.rows() - i).min(self.columns() - j);
            for dx in 1..max_delta {
                if self.check_square(i as i64, j as i64, dx as i64, 0) {
                    total += 1;
                }
            }
        }
        total
    }

    fn find_all_squares_from(&self, i: usize, j: usize) -> usize {
        let mut total = 0;
        if self.grid[i][j] == Tile::Tree {
            let max_delta = (self.rows() - i).max(self.columns() - j);
            for dx in 1..max_delta {
                for dy in 0..max_delta - dx {
                    if self.check_square(i as i64, j as i64, dx as i64, dy as i64) {
                        total += 1;
                    }
                }
            }
        }
        total
    }

    fn check_square(&self, i: i64, j: i64, dx: i64, dy: i64) -> bool {
        let right = self.check(i + dx, j + dy);
        let down = self.check(i - dy, j + dx);
        let opposite = self.check(i + dx - dy, j + dx + dy);
        right && down && opposite
    }

    fn check(&self, x: i64, y: i64) -> bool {
        0 <= x
            && x < self.rows() as i64
            && 0 <= y
            && y < self.columns() as i64
            && self.grid[x as usize][y as usize] == Tile::Tree
    }
}
fn part2(map: &Map) -> usize {
    let mut total = 0;
    for i in 0..map.rows() - 1 {
        for j in 0..map.columns() {
            total += map.find_all_squares_from(i, j)
        }
    }
    total
}
fn part1(map: &Map) -> usize {
    let mut total = 0;
    for i in 0..map.rows() - 1 {
        for j in 0..map.columns() {
            total += map.find_fixed_squares_from(i, j)
        }
    }
    total
}
pub fn solve() {
    let data = std::fs::read_to_string("3.txt").unwrap();
    let map = Map::new(&data);
    println!("Day 3");
    println!("Part 1: {}", part1(&map));
    println!("Part 2: {}", part2(&map));
}
