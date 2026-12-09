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

fn calc(lines: &Vec<String>, start_offset: usize) -> String {
    let instructions = Instructions::new(lines);
    let mut value = instructions.value.clone();
    let start = instructions.start + start_offset;
    let final_len = start + instructions.length;
    let mut offset = 0usize;

    for i in 0..10000 {
        if value.len() >= final_len {
            break;
        }
        let mut old_len = value.len();
        if i%100 == 0 {
            info!("Step {}, len {}, offset {}", i+1, old_len, offset);
        }
        if old_len > 3000000 {
            debug!("shift and forget the middle 1M chars");
            break;
            value.drain(1000000..2000000);
            offset += 1000000;
            old_len = value.len();
            //debug!("offset {}, len {}", offset, old_len);
        }
        //debug!("{}", value.iter().collect::<String>());
        //debug!("{}{}{}{}", " ".repeat(i), "^".repeat(i+1), " ".repeat(old_len-i-1), "v".repeat(i+1));
        //debug!("extending {} to {}", i, 2*i+1);
        value.extend_from_within(i..2*i+1);
        value[old_len..].reverse();
        //debug!("{}", value.iter().collect::<String>());
        //debug!("");
    }
    let v = value[..2000].iter().collect::<String>();
    debug!("end value {}", v);
    for (i,(pos,_)) in v.match_indices("caedebcaedc").enumerate() {
        debug!("{} {}", pos, v[pos..pos+26+i].to_string());
    }
    let start2 = match start-1 {
        x if x < 1000000 => x,
        x => (x%1000000) + 1000000
    };
    let mut len = start2 + instructions.length;
    value[start2..len].iter().collect()
}

fn calc2(lines: &Vec<String>, start_offset: usize) -> String {
    let instructions = Instructions::new(lines);
    let mut value = instructions.value.clone();
    let start = instructions.start.clone() + start_offset;
    let final_len = start.clone() + instructions.length;

    // get a good start to pull from
    for i in 0..10000 {
        if value.len() >= final_len*2 {
            break;
        }
        let mut old_len = value.len();
        if i%100 == 0 {
            info!("Step {}, len {}", i+1, old_len);
        }
        //debug!("{}", value.iter().collect::<String>());
        //debug!("{}{}{}{}", " ".repeat(i), "^".repeat(i+1), " ".repeat(old_len-i-1), "v".repeat(i+1));
        //debug!("extending {} to {}", i, 2*i+1);
        value.extend_from_within(i..2*i+1);
        value[old_len..].reverse();
        //debug!("{}", value.iter().collect::<String>());
        //debug!("");
    }

    // use triangular numbers to find the iteration of the string we're looking for
    let t = ((1.+(8.*(final_len - instructions.value.len()) as f32+1.).sqrt())/2.).floor() as usize;
    info!("T = {}", t);
    // get final length of string
    let t_len = t*(t+1)/2 + instructions.value.len();
    info!("string len = {} ({})", t_len, t*(t+1)/2);
    // get position from end of string
    let chars_from_end = t_len - start;
    info!("chars from end = {}", chars_from_end);

    value[t+chars_from_end-instructions.length..t+chars_from_end].iter().rev().collect()
}

fn main() {
    let _ = env_logger::init();
    let lines = read_lines("input");
    let ret = calc2(&lines, 100000000000000);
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
Password start: 62
Password length: 8
".lines().map(String::from).collect();

        let ret = calc2(&sample, 0);
        assert_eq!(ret, "eacbedea".to_string());
    }

    #[test]
    fn long() {
        init_logger();

        let sample: Vec<String> = "
Seed: abcde
Password start: 60
Password length: 8
".lines().map(String::from).collect();

        let ret = calc2(&sample, 100000000000000);
        assert_eq!(ret, "edebcaac".to_string());
    }
}
