use itertools::Itertools;

fn parse(data: &str) -> (Vec<char>, usize, usize) {
    let (seed, start, size) = data
        .lines()
        .map(|line| line.split(": ").skip(1).next().unwrap())
        .collect_tuple()
        .unwrap();
    (
        seed.to_string().chars().collect(),
        start.parse::<usize>().unwrap(),
        size.parse::<usize>().unwrap(),
    )
}

fn naive_expand(seed: &Vec<char>, start: &usize, length: &usize) -> String {
    let mut current: Vec<char> = seed.clone();
    let mut step = 0;
    loop {
        if current.len() >= *start + *length {
            break;
        }
        let suffix: Vec<char> = current[step..step + (step + 1)]
            .iter()
            .rev()
            .cloned()
            .collect();
        current.extend(suffix);
        step += 1;
    }
    current[start - 1..start - 1 + *length].iter().collect()
}
fn steps_to_cover_index(seed_len: &usize, index: &usize) -> usize {
    // total_length = seed_len + 1+2+3... = seed_len + steps(steps+1)/2
    // index =< seed_len + steps(steps+1)/2
    // steps(steps+1) +2*seed_len -2*index >=0
    // steps^2 + steps + 2*(seed_len-index) >= 0
    // delta = 1^2 -4*1*2*(seed_len-index)
    // x = -1 -+ sqrt(1 -4*2*(seed_len-index))/2
    let a = 1f64;
    let b = 1f64;
    let c = -2f64 * (index - seed_len) as f64;
    let delta = b * b - 4f64 * a * c;
    let delta_sqrt = delta.sqrt();
    let x1 = (-b - delta_sqrt) / 2f64;
    let x2 = (-b + delta_sqrt) / 2f64;
    let positive_solution = if x1 > 0f64 { x1 } else { x2 };
    positive_solution as usize + 1
}

fn char_at(seed: &Vec<char>, index: usize) -> char {
    let seed_len = seed.len();
    if index < seed_len {
        seed.get(index).unwrap().clone()
    } else {
        let steps = steps_to_cover_index(&seed_len, &index);
        let total_length = seed_len + (steps * (steps + 1)) / 2;
        // offset of the index counting from the end of full string,
        // eg. index=30, total length=34, then offset is 5 because it's fifth element from the end
        let offset = total_length - index - 1;
        // segment that was copied to cover our index always starts at steps-1
        let source_index = offset + steps - 1;
        char_at(seed, source_index)
    }
}

fn password(seed: &Vec<char>, start: &usize, length: &usize) -> String {
    (0usize..*length)
        .map(|index| char_at(seed, start -1 + index))
        .collect()
}
pub fn solve() {
    let data = std::fs::read_to_string("8.txt").unwrap();
    let (seed, start, length) = parse(&data);
    println!("Day 8");
    println!("Part 1 (naive): {}", naive_expand(&seed, &start, &length));
    println!("Part 1 (fast): {}", password(&seed, &start, &length));
    println!(
        "Part 2: {}",
        password(&seed, &(start + 100000000000000), &length)
    );
}
