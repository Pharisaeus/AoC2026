use itertools::Itertools;
use std::collections::HashSet;

trait Button {
    fn press(&self, display: &Microwave) -> Microwave;
}
struct Backspace;
struct Oct;
struct Replace {
    from: char,
    to: char,
}
struct Div {
    divisor: u64,
}
struct Mul {
    multiplier: u64,
}
struct Append {
    c: char,
}
impl Button for Backspace {
    fn press(&self, m: &Microwave) -> Microwave {
        let display = m.display.iter().rev().skip(1).rev().cloned().collect();
        Microwave { display }
    }
}
impl Button for Oct {
    fn press(&self, m: &Microwave) -> Microwave {
        let value = m.value();
        let octal = format!("{value:o}");
        let display = octal.chars().collect();
        Microwave { display }
    }
}
impl Button for Replace {
    fn press(&self, m: &Microwave) -> Microwave {
        let display = m
            .display
            .iter()
            .map(|c| {
                if (c == &self.from) {
                    self.to
                } else {
                    c.clone()
                }
            })
            .collect();
        Microwave { display }
    }
}
impl Button for Append {
    fn press(&self, m: &Microwave) -> Microwave {
        let value = m.value();
        let mut display;
        if value == 0 {
            display = vec![self.c];
        } else {
            display = m.display.clone();
            display.push(self.c);
        }
        Microwave { display }
    }
}
impl Button for Div {
    fn press(&self, display: &Microwave) -> Microwave {
        let value = display.value();
        let new = value / self.divisor;
        let a_str = new.to_string();
        let display = a_str.chars().collect();
        Microwave { display }
    }
}
impl Button for Mul {
    fn press(&self, display: &Microwave) -> Microwave {
        let value = display.value();
        let new = value * self.multiplier;
        let a_str = new.to_string();
        let display = a_str.chars().collect();
        Microwave { display }
    }
}

fn parse_button(input: &str) -> Box<dyn Button> {
    let data = input.replace("[", "").replace("]", "");
    if data.contains("bksp") {
        Box::new(Backspace)
    } else if data.contains("oct") {
        Box::new(Oct)
    } else if data.contains("->") {
        let (a, b) = data.split("->").collect_tuple().unwrap();
        let from = a.chars().next().unwrap();
        let to = b.chars().next().unwrap();
        Box::new(Replace { from, to })
    } else if data.contains("/") {
        let divisor = data
            .chars()
            .skip(1)
            .collect::<String>()
            .parse::<u64>()
            .unwrap();
        Box::new(Div { divisor })
    } else if data.contains("*") {
        let multiplier = data
            .chars()
            .skip(1)
            .collect::<String>()
            .parse::<u64>()
            .unwrap();
        Box::new(Mul { multiplier })
    } else {
        Box::new(Append {
            c: data.chars().next().unwrap(),
        })
    }
}
struct Microwave {
    display: Vec<char>,
}

impl Microwave {
    fn from_value(value: u64) -> Self {
        let display = value.to_string().chars().collect();
        Self { display }
    }
    fn press_button(&self, button: &dyn Button) -> Microwave {
        button.press(&self)
    }

    fn value(&self) -> u64 {
        self.display
            .iter()
            .collect::<String>()
            .parse::<u64>()
            .unwrap_or(0)
    }
}

fn check_buttons(start_values: &HashSet<u64>, buttons: &Vec<Box<dyn Button>>) -> HashSet<u64> {
    let mut reachable_values: HashSet<u64> = HashSet::new();
    for start in start_values {
        let m = Microwave::from_value(*start);
        for button in buttons {
            let value = m.press_button(button.as_ref()).value();
            reachable_values.insert(value);
        }
    }
    reachable_values
}

fn part2(buttons: &Vec<Box<dyn Button>>) -> u64 {
    let mut reached_values = HashSet::new();
    let mut current_starts = HashSet::new();
    current_starts.insert(0);
    loop {
        let next_stage = check_buttons(&current_starts, buttons);
        current_starts = next_stage
            .difference(&reached_values)
            .filter(|&&x| x <= 9999)
            .map(|&x| x)
            .collect();
        if current_starts.is_empty() {
            break;
        }
        reached_values.extend(&current_starts);
    }
    reached_values.iter().sum()
}

fn part1(buttons: &Vec<Box<dyn Button>>) -> u64 {
    let mut reached_values = HashSet::new();
    let mut current_starts = HashSet::new();
    current_starts.insert(0);
    for _ in 1..=3 {
        let next_stage = check_buttons(&current_starts, buttons);
        current_starts = next_stage.difference(&reached_values).cloned().collect();
        reached_values.extend(&current_starts);
    }
    reached_values.iter().sum()
}
pub fn solve() {
    let data = std::fs::read_to_string("5.txt").unwrap();
    let commands = data.split(" ").map(|x| parse_button(x)).collect();
    println!("Part 1: {}", part1(&commands));
    println!("Part 2: {}", part2(&commands));
}
