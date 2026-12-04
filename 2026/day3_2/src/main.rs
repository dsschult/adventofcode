use std::fs::read_to_string;
use std::fmt;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

const TREE: &char = &'#';

#[derive(Clone, Eq, PartialEq, Debug)]
struct Board {
    layout: Vec<Vec<bool>>,
    edge: u8
}

impl Board {
    fn new(lines: &Vec<String>) -> Self {
        let b = Board {
            layout: lines.iter()
                         .filter(|line| !line.is_empty())
                         .map(|line| line.chars().filter(|c| !c.is_whitespace()).map(|c| c == *TREE).collect())
                         .collect(),
            edge: 0
        };
        for row in b.layout.iter() {
            if b.layout.len() != row.len() {
                panic!("Board is not square!");
            }
        }
        b
    }

    fn len(&self) -> usize {
        self.layout.len()
    }

    fn core(&self) -> Self {
        let len = self.len()-1;
        Board{
            layout: self.layout[..len].iter().map(|line| line[..len].iter().map(|v| *v).collect()).collect(),
            edge: 0
        }
    }

    fn right_edge(&self) -> Self {
        let len = self.len()-1;
        Board{
            layout: self.layout[..len].iter().map(|line| line[1..].iter().map(|v| *v).collect()).collect(),
            edge: 1
        }
    }

    fn bottom_edge(&self) -> Self {
        let len = self.len()-1;
        Board{
            layout: self.layout[1..].iter().map(|line| line[..len].iter().map(|v| *v).collect()).collect(),
            edge: 2
        }
    }

    fn squares(&self, cache: &mut HashMap::<Self,usize>) -> usize {
        if self.len() < 2 {
            panic!("len < 2. no squares possible");
        }
        if self.len() == 2 {
            return (self.layout[0][0] && self.layout[0][1] && self.layout[1][0] && self.layout[1][1]).into();
        }

        let mut total = 0;

        if self.edge == 0 {
            // do core
            let core = self.core();
            total += match cache.get(&core) {
                Some(x) => *x,
                None => core.squares(cache)
            };
        }

        if self.edge <= 1 {
            // do right edge
            let redge = self.right_edge();
            total += match cache.get(&redge) {
                Some(x) => *x,
                None => redge.squares(cache)
            };
            //println!("redge: {} = {}", redge, total);
        }

        if self.edge == 0 || self.edge == 2 {
            // do bottom edge
            let bedge = self.bottom_edge();
            total += match cache.get(&bedge) {
                Some(x) => *x,
                None => bedge.squares(cache)
            };
            //println!("bedge: {} = {}", bedge, total);
        }
        
        // do right bottom corner
        let len = self.len()-1;
        //println!("Board {}\n  len={}, corner value {}", self, self.len(), self.layout[len][len]);
        if self.layout[len][len] {
            //println!("checking corners");
            for l2 in 1..len+1 {
                // check only corners of this size, from the bottom right
                //println!("  checking corner {} {}", len-l2,len);
                if self.layout[len-l2][len-l2] && self.layout[len-l2][len] && self.layout[len][len-l2] && self.layout[len][len] {
                    //println!("  corner {} +1", l2);
                    total += 1;
                }
            }
        }

        // do rotations
        for l2 in 2..len+1 {
            for rot in 1..l2 {
                // check side rotated by rot
                //println!("  checking rot {} at l2 {}", rot, l2);
                if self.layout[len-l2][len-l2+rot] && self.layout[len-l2+rot][len] && self.layout[len][len-rot] && self.layout[len-rot][len-l2] {
                    //println!("  rot {} +1", rot);
                    total += 1;
                }
            }
        }

        //println!("Board {} total {} total={}", self.edge, self, total);
        cache.insert(self.clone(), total);

        total
    }
}

impl Hash for Board {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (&self.layout, &self.edge).hash(state);
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for line in self.layout.iter() {
            write!(f, "\n")?;
            for c in line.iter() {
                let o = match c { false => '.', true => '#' };
                write!(f, "{}", o)?;
            }
        }
        write!(f, " ")
    }
}

fn num_squares(lines: &Vec<String>) -> usize {
    let full_board = Board::new(lines);
    let mut cache = HashMap::<Board,usize>::new();

    full_board.squares(&mut cache)
}


fn main() {
    let lines = read_lines("input");
    let s = num_squares(&lines);
    println!("Num squares: {}", s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_0() {
        let sample: Vec<String> = "
##
##
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 1);
    }

    #[test]
    fn test_1() {
        let sample: Vec<String> = "
###
###
###
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 6);
    }

    #[test]
    fn test_2() {
        let sample: Vec<String> = "
#...#
.....
.....
.....
#...#
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 1);
    }

    #[test]
    fn test_3() {
        let sample: Vec<String> = "
.#..#
.....
.....
.#..#
.....
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 1);
    }

    #[test]
    fn test_4() {
        let sample: Vec<String> = "
.....
.....
.##..
.##..
.....
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 1);
    }


    #[test]
    fn test_8() {
        let sample: Vec<String> = "
.#...
....#
.....
#....
...#.
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 1);
    }

    #[test]
    fn test_9() {
        let sample: Vec<String> = "
..#..
.....
#...#
.....
..#..
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 1);
    }

    #[test]
    fn test_10() {
        let sample: Vec<String> = "
....#..
.......
#......
.......
......#
.......
..#....
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 1);
    }

    #[test]
    fn test_11() {
        let sample: Vec<String> = "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 6);
    }

    #[test]
    fn test_12() {
        let sample: Vec<String> = "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 6);
    }

    #[test]
    fn test_13() {
        let sample: Vec<String> = "
#.###
.##.#
##.##
.#.#.
.##.#
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 5);
    }

    #[test]
    fn test_14() {
        let sample: Vec<String> = "
#######
#######
#######
#######
#######
#######
#######
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 196);
    }

    #[test]
    fn test_15() {
        let sample: Vec<String> = "
..s....
....#..
.#....#
...#...
s....#.
..#....
....#..
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 3);
    }

    #[test]
    fn test_16() {
        let sample: Vec<String> = "
.....
..#..
....#
.#...
...#.
".lines().map(String::from).collect();

        let s = num_squares(&sample);
        assert_eq!(s, 1);
    }
}
