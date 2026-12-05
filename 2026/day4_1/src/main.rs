use std::fs::read_to_string;
use std::collections::BinaryHeap;
use std::cmp::Ordering;
use log::{debug, info, warn};

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

#[derive(Clone, Eq, Debug)]
struct HeapVal {
    len: usize,
    inst: Vec<char>
}

impl HeapVal {
    fn new() -> Self {
        HeapVal{ len: 0, inst: Vec::new() }
    }

    fn from(parent: &Self) -> Self {
        HeapVal{ len: parent.len+1, inst: parent.inst.clone() }
    }

    fn from_add(parent: &Self, add: &char) -> Self {
        let mut inst = parent.inst.clone();
        inst.push(*add);
        HeapVal{ len: parent.len+1, inst: inst }
    }
}

// reverse comparisons to create min heap
impl Ord for HeapVal {
    fn cmp(&self, other: &Self) -> Ordering {
        other.inst.len().cmp(&self.inst.len())
            .then_with(|| self.len.cmp(&other.len))
    }
}
impl PartialOrd for HeapVal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for HeapVal {
    fn eq(&self, other: &Self) -> bool {
        self.inst.len() == other.inst.len() && self.len == other.len
    }
}

fn valid_instructions(code: &[char], inst: &Vec<char>) -> bool {
    if inst.len() == 0 {
        return false;
    }
    let mut inst_pos = 0;
    for c in code {
        let i = inst[inst_pos];
        inst_pos += 1;
        if inst_pos >= inst.len() {
            inst_pos = 0;
        }

        match (*c,i) {
            ('?',_) => {},
            (cc,ii) if cc == ii => {},
            (cc,ii) => {
                debug!("mismatch between code {:?} and inst {:?}", code, inst);
                return false;
            }
        };
    }
    true
}

struct Barcode {
    code: Vec<char>
}

impl Barcode {
    fn new(s: &str) -> Self {
        Barcode{code: s.chars().collect()}
    }

    fn min_instructions(&self) -> usize {
        let mut heap: BinaryHeap<HeapVal> = BinaryHeap::from([HeapVal::new()]);

        while !heap.is_empty() {
            let current = heap.pop().unwrap();
            if current.len == self.code.len() {
                return current.inst.len();
            }
            let next_char = self.code[current.len];
            debug!("current {:?} next_char {}", current, next_char);
            if next_char == '?' {
                // char can be anything, so test all
                let next = HeapVal::from(&current);
                if valid_instructions(&self.code[..next.len], &next.inst) {
                    heap.push(next);
                }
                for c in "roygbv".chars() {
                    let next = HeapVal::from_add(&current, &c);
                    if valid_instructions(&self.code[..next.len], &next.inst) {
                        heap.push(next);
                    }
                }
            } else {
                // char must be this
                let next = HeapVal::from(&current);
                if valid_instructions(&self.code[..next.len],&next.inst) {
                    heap.push(next);
                }

                let next = HeapVal::from_add(&current, &next_char);
                if valid_instructions(&self.code[..next.len], &next.inst) {
                    heap.push(next);
                }
            }
        }
        panic!("should not reach here");
    }
}

fn sum(lines: &Vec<String>) -> usize {
    lines.iter().map(|line| Barcode{code: line.chars().collect()}.min_instructions()).sum()
}

fn main() {
    let _ = env_logger::init();
    let lines = read_lines("input");
    let s = sum(&lines);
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
    fn test_0() {
        init_logger();
        let sample: Vec<String> = "
rgbrgbrgbr
".lines().map(String::from).collect();

        let s = sum(&sample);
        assert_eq!(s, 3);
    }

    #[test]
    fn test_1() {
        init_logger();
        let sample: Vec<String> = "
?rv
".lines().map(String::from).collect();

        let s = sum(&sample);
        assert_eq!(s, 2);
    }

    #[test]
    fn test_2() {
        init_logger();
        let sample: Vec<String> = "
o??v???y
".lines().map(String::from).collect();

        let s = sum(&sample);
        assert_eq!(s, 5);
    }

    #[test]
    fn test_3() {
        init_logger();
        let sample: Vec<String> = "
??bg?v??
".lines().map(String::from).collect();

        let s = sum(&sample);
        assert_eq!(s, 4);
    }

    #[test]
    fn test_4() {
        init_logger();
        let sample: Vec<String> = "
??b?????
".lines().map(String::from).collect();

        let s = sum(&sample);
        assert_eq!(s, 1);
    }

    #[test]
    fn test_5() {
        init_logger();
        let sample: Vec<String> = "
???
".lines().map(String::from).collect();

        let s = sum(&sample);
        assert_eq!(s, 1);
    }

    #[test]
    fn test_8() {
        init_logger();
        let sample: Vec<String> = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
".lines().map(String::from).collect();

        let s = sum(&sample);
        assert_eq!(s, 16);
    }
}
