use std::fs::read_to_string;
//use std::collections::HashSet;
use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::cmp::Ordering;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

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

#[derive(Debug, Clone, Eq, PartialEq)]
struct Crucible {
    heat_loss: usize,
    pos: Move,
    //full_path: Vec<Move>,
}

impl Crucible {
    fn new(m: Move) -> Crucible {
        Crucible{
            heat_loss: 0,
            pos: m,
            //full_path: vec![m],
        }
    }

    /*fn pos<'a>(&'a self) -> &'a Move {
        self.full_path.last().unwrap()
    }*/
}
impl Ord for Crucible {
    fn cmp(&self, other: &Self) -> Ordering {
        other.heat_loss.cmp(&self.heat_loss)
    }
}
impl PartialOrd for Crucible {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}


#[derive(Debug, Clone, Eq, PartialEq)]
struct Grid {
    rows: Vec<Vec<u8>>,
    row_len: i32,
    col_len: i32,
}

impl Grid {
    fn new(lines: &Vec<String>) -> Grid {
        let r = lines.iter().map(|x| x.chars().map(|a| a.to_digit(10).unwrap() as u8).collect::<Vec<_>>()).collect::<Vec<_>>();
        let r_len = r.len() as i32 - 1;
        let c_len = r[0].len() as i32 - 1;
        Grid{ rows: r, row_len: r_len, col_len: c_len }
    }

    fn get_heat(&self, pos: (i32,i32)) -> usize {
        if pos.0 < 0 || pos.0 > self.row_len || pos.1 < 0 || pos.1 > self.col_len {
            0
        } else {
            self.rows[pos.0 as usize][pos.1 as usize] as usize
        }
    }

    fn next_chain(&self, c: Crucible) -> Vec<Crucible> {
        // plot all moves in a straight line at once
        let pos = c.pos;
        let (x,y) = pos.pos;
        let mut possible_pos = Vec::new();
        if pos.dir != Direction::Up && pos.dir != Direction::Down {
            let mut h = self.get_heat((x-1,y))+self.get_heat((x-2,y))+self.get_heat((x-3,y))+self.get_heat((x-4,y));
            possible_pos.push((Move{pos: (x-4,y), dir: Direction::Up}, h));
            h += self.get_heat((x-5,y));
            possible_pos.push((Move{pos: (x-5,y), dir: Direction::Up}, h));
            h += self.get_heat((x-6,y));
            possible_pos.push((Move{pos: (x-6,y), dir: Direction::Up}, h));
            h += self.get_heat((x-7,y));
            possible_pos.push((Move{pos: (x-7,y), dir: Direction::Up}, h));
            h += self.get_heat((x-8,y));
            possible_pos.push((Move{pos: (x-8,y), dir: Direction::Up}, h));
            h += self.get_heat((x-9,y));
            possible_pos.push((Move{pos: (x-9,y), dir: Direction::Up}, h));
            h += self.get_heat((x-10,y));
            possible_pos.push((Move{pos: (x-10,y), dir: Direction::Up}, h));

            h = self.get_heat((x+1,y))+self.get_heat((x+2,y))+self.get_heat((x+3,y))+self.get_heat((x+4,y));
            possible_pos.push((Move{pos: (x+4,y), dir: Direction::Down}, h));
            h += self.get_heat((x+5,y));
            possible_pos.push((Move{pos: (x+5,y), dir: Direction::Down}, h));
            h += self.get_heat((x+6,y));
            possible_pos.push((Move{pos: (x+6,y), dir: Direction::Down}, h));
            h += self.get_heat((x+7,y));
            possible_pos.push((Move{pos: (x+7,y), dir: Direction::Down}, h));
            h += self.get_heat((x+8,y));
            possible_pos.push((Move{pos: (x+8,y), dir: Direction::Down}, h));
            h += self.get_heat((x+9,y));
            possible_pos.push((Move{pos: (x+9,y), dir: Direction::Down}, h));
            h += self.get_heat((x+10,y));
            possible_pos.push((Move{pos: (x+10,y), dir: Direction::Down}, h));
        }
        if pos.dir != Direction::Left && pos.dir != Direction::Right {
            let mut h = self.get_heat((x,y-1))+self.get_heat((x,y-2))+self.get_heat((x,y-3))+self.get_heat((x,y-4));
            possible_pos.push((Move{pos: (x,y-4), dir: Direction::Left}, h));
            h += self.get_heat((x,y-5));
            possible_pos.push((Move{pos: (x,y-5), dir: Direction::Left}, h));
            h += self.get_heat((x,y-6));
            possible_pos.push((Move{pos: (x,y-6), dir: Direction::Left}, h));
            h += self.get_heat((x,y-7));
            possible_pos.push((Move{pos: (x,y-7), dir: Direction::Left}, h));
            h += self.get_heat((x,y-8));
            possible_pos.push((Move{pos: (x,y-8), dir: Direction::Left}, h));
            h += self.get_heat((x,y-9));
            possible_pos.push((Move{pos: (x,y-9), dir: Direction::Left}, h));
            h += self.get_heat((x,y-10));
            possible_pos.push((Move{pos: (x,y-10), dir: Direction::Left}, h));

            h = self.get_heat((x,y+1))+self.get_heat((x,y+2))+self.get_heat((x,y+3))+self.get_heat((x,y+4));
            possible_pos.push((Move{pos: (x,y+4), dir: Direction::Right}, h));
            h += self.get_heat((x,y+5));
            possible_pos.push((Move{pos: (x,y+5), dir: Direction::Right}, h));
            h += self.get_heat((x,y+6));
            possible_pos.push((Move{pos: (x,y+6), dir: Direction::Right}, h));
            h += self.get_heat((x,y+7));
            possible_pos.push((Move{pos: (x,y+7), dir: Direction::Right}, h));
            h += self.get_heat((x,y+8));
            possible_pos.push((Move{pos: (x,y+8), dir: Direction::Right}, h));
            h += self.get_heat((x,y+9));
            possible_pos.push((Move{pos: (x,y+9), dir: Direction::Right}, h));
            h += self.get_heat((x,y+10));
            possible_pos.push((Move{pos: (x,y+10), dir: Direction::Right}, h));
        }

        let mut ret = Vec::new();
        for (pos,heat) in possible_pos.into_iter() {
            if pos.pos.0 < 0 || pos.pos.0 > self.row_len || pos.pos.1 < 0 || pos.pos.1 > self.col_len {
                continue;
            }
            //println!("moving {:?} to {:?}", c.pos(), pos);
            //let mut h = c.hist.clone();
            //h.insert(c.pos().clone());
            //let mut fp = c.full_path.clone();
            //fp.push(pos);
            ret.push(Crucible{
                heat_loss: c.heat_loss + heat,
                pos: pos,
                //full_path: fp,
            });
        }
        ret
    }

    fn least_heat_loss(&self, start: (i32,i32), end: (i32,i32)) -> usize {
        // starting state
        let mut positions = BinaryHeap::from([Crucible::new(Move{pos:start,dir:Direction::Other})]);
        //let mut positions = vec![Crucible::new(start)];
        //let mut visited: Vec<Vec<bool>> = vec![vec![false; self.col_len as usize]; self.row_len as usize];
        let mut cache = HashMap::new();

        let mut min_path_sum = None;
        let mut num_steps = 0;

        while !positions.is_empty() {
            num_steps += 1;
            let cur = positions.pop().unwrap();
            if min_path_sum != None && min_path_sum.unwrap() < cur.heat_loss {
                break;
            }
            if num_steps % 100000 == 0 {
                println!("min path currently: {}\tcache size={}\theap size={}", cur.heat_loss, cache.len(), positions.len());
            }
            if num_steps > 1000000000 {
                panic!("too many steps");
            }
            for c in self.next_chain(cur).into_iter() {
                if c.pos.pos == end {
                    if min_path_sum == None || c.heat_loss < min_path_sum.unwrap() {
                        println!("min path: {:?}", c);
                        min_path_sum = Some(c.heat_loss);
                    }
                } else {
                    let last = c.pos.clone();
                    match cache.get(&last) {
                        Some(x) => {
                            if c.heat_loss > *x {
                                //println!("dropping path {:?}", c);
                                continue;
                            }
                        },
                        None => { },
                    };
                    cache.insert(last, c.heat_loss);
                    positions.push(c);
                }
            }
            /*if cache.get(&b).is_some() {
                continue;
            } else {
                cache.insert(b.clone());
            }*/
            //println!("energizing {:?}", b.pos);
        }
        min_path_sum.unwrap()
    }
}


fn main() {
    let lines = read_lines("input");
    
    let g = Grid::new(&lines);
    println!("heat loss: {}", g.least_heat_loss((0,0), (g.row_len, g.col_len)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        let sample: Vec<String> = "2413432311323
3215453535623
3255245654254
3446585845452
4546657867536
1438598798454
4457876987766
3637877979653
4654967986887
4564679986453
1224686865563
2546548887735
4322674655533
".lines().map(String::from).collect();

        let g = Grid::new(&sample);

        assert_eq!(g.least_heat_loss((0,0), (g.row_len, g.col_len)), 94);
    }
    #[test]
    fn test_two() {
        let sample: Vec<String> = "111111111111
999999999991
999999999991
999999999991
999999999991
".lines().map(String::from).collect();

        let g = Grid::new(&sample);

        assert_eq!(g.least_heat_loss((0,0), (g.row_len, g.col_len)), 71);
    }
}
