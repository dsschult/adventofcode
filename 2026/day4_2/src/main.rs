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
    code.iter().zip(inst.iter().cycle()).all(|(x,y)| *x == '?' || x == y)
}

fn match_code_chunks(code: &Vec<char>, code2: &Vec<char>) -> bool {
    if code.len() == 0 || code.len() != code2.len() {
        return false;
    }
    for (c1, c2) in code.iter().zip(code2.iter()) {
        match (*c1, *c2) {
            ('?',_) => {},
            (_,'?') => {},
            (cc1, cc2) if cc1 == cc2 => {},
            (cc,ii) => {
                debug!("mismatch between code {:?} and code {:?}", code, code2);
                return false;
            }
        }
    }
    true
}

#[derive(PartialEq, Debug)]
struct Barcode {
    code: Vec<char>
}

impl Barcode {
    fn new(s: &str) -> Self {
        Barcode{code: s.chars().collect()}
    }

    fn find_splits(&self) -> Vec<Barcode> {
        // try splitting by each prime number <= half the length of the code
        // then test to see if each split is valid against each other
        // return the smallest split size
        for split_size in 2..self.code.len()-1 {
            debug!("trying {} chunks, split size {}", self.code.len()/split_size, split_size);
            let splits: Vec<_> = self.code.chunks(split_size).map(|c| {
                let mut v = c.to_vec();
                v.resize(split_size, '?');
                v
            }).collect();
            let mut bad_match = false;
            for (i, c) in splits.iter().enumerate() {
                for c2 in &splits[i+1..] {
                    if !match_code_chunks(c, c2) {
                        bad_match = true;
                        break;
                    }
                }
                if bad_match {
                    break;
                }
            }
            if !bad_match {
                return splits.into_iter().map(|x| Barcode{code: x}).collect();
            }
        }
        // if no splits are available, just return a single split with self
        return vec![Barcode{code: self.code.clone()}]
    }

    fn min_instructions(&self) -> usize {
        let mut heap: BTreeSet<BTreeVal> = BTreeSet::from([BTreeVal(Vec::new())]);

        for len in 0..self.code.len() {
            let next_char = self.code[len];
            let cur_code = &self.code[..len+1];
            warn!("on char {} of {}, heap len={}", len+1, self.code.len(), heap.len());
            info!("code {} next_char {}", cur_code.iter().collect::<String>(), next_char);
            let mut new_heap = BTreeSet::new();
            while !heap.is_empty() {
                let current = heap.pop_first().unwrap();
                debug!("current: {:?}", current);
                if next_char == '?' {
                    // char can be anything, so test all
                    if valid_instructions(&self.code[..], &current.0) {
                        new_heap.insert(current.clone());
                    }
                    if self.code[0] == '?' {
                        for c in "roygbv".chars() {
                            let next = BTreeVal::from_add(&current, &c);
                            if valid_instructions(cur_code, &next.0) {
                                new_heap.insert(next);
                            }
                        }
                    } else {
                        // just pick one and go - it doesn't matter
                        let next = BTreeVal::from_add(&current, &'r');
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
    let orig_barcode = Barcode::new(lines.join("").as_str());
    let mut splits = orig_barcode.find_splits();
    let len = splits.len();
    warn!("split into {} codes", len);
    let mut merged = splits.pop().unwrap();
    for s in splits.into_iter() {
        for i in 0..merged.code.len() {
            match (merged.code[i], s.code[i]) {
                ('?', x) if x != '?' => {
                    merged.code[i] = x;
                },
                _ => {}
            };
        }
    }
    warn!("merged code: {:?}", merged.code);
    if merged.code.len() < orig_barcode.code.len() {
        merged.code.extend_from_within(..);
    }
    merged.min_instructions()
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
    fn split_0() {
        init_logger();
        let code = Barcode::new("rgbrgb");
        assert_eq!(code.find_splits(), vec![Barcode::new("rgb"), Barcode::new("rgb")]);
    }

    #[test]
    fn split_1() {
        init_logger();
        let code = Barcode::new("rgbrgbrgb");
        assert_eq!(code.find_splits(), vec![Barcode::new("rgb"), Barcode::new("rgb"), Barcode::new("rgb")]);
    }

    #[test]
    fn split_2() {
        init_logger();
        let code = Barcode::new("rgbrgbrgbrgb");
        assert_eq!(code.find_splits(), vec![Barcode::new("rgb"), Barcode::new("rgb"), Barcode::new("rgb"), Barcode::new("rgb")]);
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
