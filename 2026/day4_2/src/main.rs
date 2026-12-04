use std::fs::read_to_string;
use std::collections::BTreeSet;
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
    inst: Vec<char>
}

impl HeapVal {
    fn new() -> Self {
        HeapVal{ inst: Vec::new() }
    }

    fn from(parent: &Self) -> Self {
        HeapVal{ inst: parent.inst.clone() }
    }

    fn from_add(parent: &Self, add: &char) -> Self {
        let mut inst = parent.inst.clone();
        inst.push(*add);
        HeapVal{ inst: inst }
    }
}

// reverse comparisons to create min heap
impl Ord for HeapVal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.inst.len().cmp(&other.inst.len())
    }
}
impl PartialOrd for HeapVal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for HeapVal {
    fn eq(&self, other: &Self) -> bool {
        self.inst == other.inst
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct BTreeVal(Vec<char>);

impl BTreeVal {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn from_add(parent: &Self, add: &char) -> Self {
        let mut inst = parent.0.clone();
        inst.push(*add);
        Self( inst )
    }
}
impl Ord for BTreeVal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.len().cmp(&other.len())
            .then_with(|| self.0.cmp(&other.0))
    }
}
impl PartialOrd for BTreeVal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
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
        let mut heap: BTreeSet<BTreeVal> = BTreeSet::from([BTreeVal(Vec::new())]);

        for len in 0..self.code.len() {
            let next_char = self.code[len];
            let cur_code = &self.code[..len+1];
            info!("len {} code {} next_char {}", len, cur_code.iter().collect::<String>(), next_char);
            let mut new_heap = BTreeSet::new();
            while !heap.is_empty() {
                let current = heap.pop_first().unwrap();
                debug!("current: {:?}", current);
                if next_char == '?' {
                    // char can be anything, so test all
                    if valid_instructions(&self.code[..], &current.0) {
                        new_heap.insert(current.clone());
                    }
                    for c in "roygbv".chars() {
                        let next = BTreeVal::from_add(&current, &c);
                        if valid_instructions(cur_code, &next.0) {
                            new_heap.insert(next);
                        }
                    }
                } else {
                    // char must be this
                    if valid_instructions(&self.code[..], &current.0) {
                        new_heap.insert(current.clone());
                    }
                    let next = BTreeVal::from_add(&current, &next_char);
                    if valid_instructions(cur_code, &next.0) {
                        new_heap.insert(next);
                    }
                }
            }
            heap = new_heap;
            debug!("heap: {:?}", heap);
        }
        match heap.pop_first() {
            Some(x) => {
                debug!("result: {:?}", x);
                x.len()
            },
            None => panic!("nothing on heap!")
        }
    }
}

fn sum(lines: &Vec<String>) -> usize {
    info!("sum for barcode: {:?}", lines);
    Barcode{code: lines.join("").chars().collect()}.min_instructions()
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
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
".lines().map(String::from).collect();

        let s = sum(&sample);
        assert_eq!(s, 16);
    }
}
