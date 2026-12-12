use itertools::Itertools;

fn part2(numbers: &Vec<(u64, usize)>) -> u64 {
    numbers.iter().take(3).map(|(value, _)| value).product()
}
fn part1(numbers: &Vec<(u64, usize)>) -> u64 {
    numbers
        .iter()
        .rev()
        .take(3)
        .map(|(value, _)| value)
        .product()
}
pub fn solve() {
    let content = std::fs::read_to_string("1.txt").unwrap();
    let counted_and_sorted: Vec<(u64, usize)> = content
        .lines()
        .map(|x| x.parse::<u64>().unwrap())
        .counts()
        .iter()
        .sorted_by_key(|&(_, count)| count)
        .map(|(value, count)| (*value, *count))
        .collect();
    println!("Day 1");
    println!("Part 1: {:?}", part1(&counted_and_sorted));
    println!("Part 2: {:?}", part2(&counted_and_sorted));
}
