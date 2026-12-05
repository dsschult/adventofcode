use std::fs::read_to_string;
use log::{debug, info, warn};
use std::collections::HashSet;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

#[derive(Debug, PartialEq)]
enum Action {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    Remove
}

#[derive(Debug, PartialEq)]
struct Inst {
    action: Action,
    digit1: usize,
    digit2: usize
}

impl Inst {
    fn new(line: &str) -> Self {
        let mut chars = line.chars();
        // chop off [ ]
        chars.next();
        chars.next_back();

        // get action
        if let Some((x,y)) = chars.clone().as_str().split_once("->") {
            return Self{ action: Action::Replace, digit1: x.parse().expect("not a digit"), digit2: y.parse().expect("not a digit") };
        }
        match chars.clone().next().unwrap() {
            '*' => {
                chars.next();
                Self{ action: Action::Multiply, digit1: chars.as_str().parse().expect("not a digit"), digit2: 0 }
            },
            '/' => {
                chars.next();
                Self{ action: Action::Divide, digit1: chars.as_str().parse().expect("not a digit"), digit2: 0 }
            },
            'o' => {
                Self{ action: Action::Octal, digit1: 0, digit2: 0 }
            },
            'b' => {
                Self{ action: Action::Remove, digit1: 0, digit2: 0 }
            },
            _ => {
                Self{ action: Action::Append, digit1: chars.as_str().parse().expect("not a digit"), digit2: 0 }
            }
        }
    }

    fn apply(&self, val: usize) -> usize {
        match self.action {
            Action::Append => val * 10 + self.digit1,
            Action::Multiply => val * self.digit1,
            Action::Divide => val / self.digit1,
            Action::Replace => val.to_string().replace(self.digit1.to_string().as_str(), self.digit2.to_string().as_str()).parse().expect("not a digit"),
            Action::Octal => format!("{val:o}").parse().expect("not a digit"),
            Action::Remove => val.to_string().strip_suffix(|_| true).unwrap().parse().unwrap_or(0)
        }
    }
}

struct Instructions {
    insts: Vec<Inst>
}

impl Instructions {
    fn new(lines: &Vec<String>) -> Self {
        Self{ insts: lines.join("").split_whitespace().map(|x| Inst::new(x)).collect() }
    }
}

fn calc(lines: &Vec<String>) -> usize {
    let instructions = Instructions::new(lines);
    let mut values = HashSet::new();
    values.insert(0);
    for inst_a in instructions.insts.iter() {
        for inst_b in instructions.insts.iter() {
            for inst_c in instructions.insts.iter() {
                let mut val = 0;
                debug!("insts: {:?} {:?} {:?}", inst_a, inst_b, inst_c);
                val = inst_a.apply(val);
                values.insert(val);
                val = inst_b.apply(val);
                values.insert(val);
                val = inst_c.apply(val);
                values.insert(val);
            }
        }
    }
    values.iter().sum()
}

fn main() {
    let _ = env_logger::init();
    let lines = read_lines("input");
    let s = calc(&lines);
    println!("Sum: {}", s);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_logger() {
        let _ = env_logger::builder()
            // Include all events in tests
            .filter_level(log::LevelFilter::max())
            // Ensure events are captured by `cargo test`
            .is_test(true)
            // Ignore errors initializing the logger if tests race to configure it
            .try_init();
    }

    #[test]
    fn instructions() {
        init_logger();
        let insts = Instructions::new(&vec!["[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()]).insts;

        assert_eq!(insts[0].action, Action::Append);
        assert_eq!(insts[0].digit1, 9);

        assert_eq!(insts[1].action, Action::Multiply);
        assert_eq!(insts[1].digit1, 9);

        assert_eq!(insts[2].action, Action::Divide);
        assert_eq!(insts[2].digit1, 2);

        assert_eq!(insts[3].action, Action::Replace);
        assert_eq!(insts[3].digit1, 1);
        assert_eq!(insts[3].digit2, 9);

        assert_eq!(insts[4].action, Action::Octal);

        assert_eq!(insts[5].action, Action::Remove);
    }

    
    #[test]
    fn sum() {
        init_logger();
        let s = calc(&vec!["[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()]);
        assert_eq!(s, 4268);
    }
}
