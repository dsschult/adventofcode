use std::fs::read_to_string;
use std::ops::RangeInclusive;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

struct Pair(RangeInclusive<i64>, RangeInclusive<i64>);

impl Pair {
    fn new(line: &str) -> Pair {
        let parts = line.split(',').collect::<Vec<_>>();
        let r1 = parts[0].split('-').map(|x| x.parse::<i64>().unwrap()).collect::<Vec<_>>();
        let r2 = parts[1].split('-').map(|x| x.parse::<i64>().unwrap()).collect::<Vec<_>>();
        Pair(RangeInclusive::new(r1[0], r1[1]), RangeInclusive::new(r2[0], r2[1]))
    }

    fn fully_contained(&self) -> bool {
        self.0.start() <= self.1.start() && self.0.end() >= self.1.end()
        || self.1.start() <= self.0.start() && self.1.end() >= self.0.end()
    }

    fn overlap(&self) -> bool {
        self.0.end() >= self.1.start() && self.0.start() <= self.1.start()
        || self.1.end() >= self.0.start() && self.1.start() <= self.0.start()
    }
}

struct Assignments {
    pairs: Vec<Pair>,
}

impl Assignments {
    fn new(lines: &Vec<String>) -> Assignments {
        Assignments{ pairs: lines.iter().filter(|x| !x.trim().is_empty()).map(|x| Pair::new(x)).collect::<Vec<Pair>>() }
    }

    fn fully_contained_cnt(&self) -> usize {
        self.pairs.iter().filter(|x| x.fully_contained()).count()
    }

    fn overlap_cnt(&self) -> usize {
        self.pairs.iter().filter(|x| x.overlap()).count()
    }
}


fn main() {
    let lines = read_lines("input");
    
    let assign = Assignments::new(&lines);

    println!("contained cnt: {}", assign.fully_contained_cnt());
    println!("overlap cnt: {}", assign.overlap_cnt());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        let sample: Vec<String> = "2-4,6-8
2-3,4-5
5-7,7-9
2-8,3-7
6-6,4-6
2-6,4-8
".lines().map(String::from).collect();

        let assign = Assignments::new(&sample);

        assert_eq!(assign.fully_contained_cnt(), 2);
        assert_eq!(assign.overlap_cnt(), 4);
    }
}
