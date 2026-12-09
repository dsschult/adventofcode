use std::fs::read_to_string;
use log::{debug, info, warn};

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

struct Instructions {
    value: Vec<char>,
    start: usize,
    length: usize
}

impl Instructions {
    fn new(lines: &Vec<String>) -> Self {
        let mut iter = lines.into_iter().filter(|s| !s.trim().is_empty());
        Self{
            value: iter.next().unwrap().split_once(":").unwrap().1.trim().chars().collect(),
            start: iter.next().unwrap().split_once(":").unwrap().1.trim().parse().unwrap(),
            length: iter.next().unwrap().split_once(":").unwrap().1.trim().parse().unwrap(),
        }
    }
}

fn calc(lines: &Vec<String>) -> String {
    let instructions = Instructions::new(lines);
    let mut value = instructions.value.clone();
    let final_len = instructions.start + instructions.length;

    for i in 0..100000 {
        if value.len() >= final_len {
            break;
        }
        info!("Step {}:", i+1);
        debug!("{}", value.iter().collect::<String>());
        let old_len = value.len();
        debug!("{}{}{}{}", " ".repeat(i), "^".repeat(i+1), " ".repeat(old_len-i-1), "v".repeat(i+1));
        value.extend_from_within(i..2*i+1);
        value[old_len..].reverse();
        debug!("{}", value.iter().collect::<String>());
        debug!("");
    }
    debug!("end value {}", value.iter().collect::<String>());
    value[instructions.start-1..instructions.start-1+instructions.length].iter().collect()
}

fn main() {
    let _ = env_logger::init();
    let lines = read_lines("input");
    let ret = calc(&lines);
    println!("Ret: {}", ret);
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

        let sample: Vec<String> = "
Seed: abcde
Password start: 60
Password length: 8
".lines().map(String::from).collect();
        
        let inst = Instructions::new(&sample);

        assert_eq!(inst.value, vec!['a','b','c','d','e']);
        assert_eq!(inst.start, 60);
        assert_eq!(inst.length, 8);
    }

    #[test]
    fn full_test() {
        init_logger();

        let sample: Vec<String> = "
Seed: abcde
Password start: 60
Password length: 8
".lines().map(String::from).collect();

        let ret = calc(&sample);
        assert_eq!(ret, "dceacbed".to_string());
    }
}
