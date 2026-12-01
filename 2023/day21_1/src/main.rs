use std::fs::read_to_string;
use std::collections::HashSet;
//use std::collections::BinaryHeap;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

/*
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
enum Direction {
    Up,
    Down,
    Right,
    Left,
    Other,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct Move {
    pos: (i32,i32),
    dir: Direction,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct Gardener {
    steps: usize,
    pos: (i32,i32),
    //full_path: Vec<Move>,
}

impl Gardener {
    fn new(m: (i32,i32)) -> Gardener {
        Gardener{
            steps: 0,
            pos: m,
            //full_path: vec![m],
        }
    }

    /*fn pos<'a>(&'a self) -> &'a Move {
        self.full_path.last().unwrap()
    }*/
}
impl Ord for Gardener {
    fn cmp(&self, other: &Self) -> Ordering {
        other.steps.cmp(&self.steps)
    }
}
impl PartialOrd for Gardener {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}*/

#[derive(Debug, Clone, Eq, PartialEq)]
struct Grid {
    rows: Vec<Vec<char>>,
    row_len: i32,
    col_len: i32,
    start: (i32,i32),
}

impl Grid {
    fn new(lines: &Vec<String>) -> Grid {
        let r = lines.iter().map(|x| x.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
        let r_len = r.len() as i32 - 1;
        let c_len = r[0].len() as i32 - 1;
        let mut start = (-1,-1);
        for (i,row) in r.iter().enumerate() {
            for (j,c) in row.iter().enumerate() {
                if *c == 'S' {
                    start = (i as i32, j as i32);
                    break;
                }
            }
        }
        assert!(start != (-1,-1));
        Grid{ rows: r, row_len: r_len, col_len: c_len, start: start }
    }

    fn next_chain(&self, g: (i32,i32)) -> Vec<(i32,i32)> {
        // take a step in every possible direction
        let (x,y) = g;
        let mut ret = Vec::new();
        for pos in [(x+1,y),(x-1,y),(x,y-1),(x,y+1)] {
            if pos.0 < 0 || pos.0 > self.row_len || pos.1 < 0 || pos.1 > self.col_len || self.rows[pos.0 as usize][pos.1 as usize] == '#' {
                continue;
            }
            ret.push(pos);
        }
        ret
    }

    fn get_n_steps(&self, n_steps: usize) -> usize {
        // starting state
        //let mut positions = BinaryHeap::from([Gardener::new(self.start)]);
        //let mut positions = vec![Crucible::new(start)];
        //let mut visited: Vec<Vec<bool>> = vec![vec![false; self.col_len as usize]; self.row_len as usize];
        let mut cache = HashSet::from([self.start.clone()]);
        let mut cur_steps = 0;

        //let mut min_path_sum = None;
        //let mut num_steps = 0;

        while cur_steps < n_steps {
            let mut cache_new = HashSet::new();
            for pos in cache.into_iter() {
                for pos2 in self.next_chain(pos) {
                    cache_new.insert(pos2);
                }
            }
            cache = cache_new;
            cur_steps += 1;
        }
        cache.len()
    }
}



fn main() {
    let lines = read_lines("input");
    let grid = Grid::new(&lines);
    println!("Options: {}", grid.get_n_steps(64));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        let sample: Vec<String> = "...........
.....###.#.
.###.##..#.
..#.#...#..
....#.#....
.##..S####.
.##..#...#.
.......##..
.##.#.####.
.##..##.##.
...........
".lines().map(String::from).collect();

        let grid = Grid::new(&sample);
        assert_eq!(grid.get_n_steps(6), 16);
    }
}
