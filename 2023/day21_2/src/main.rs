use std::fs::read_to_string;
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
enum PlotType {
    Top,
    Bottom,
    Right,
    Left,
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct PlotMove {
    steps: usize,
    plot: PlotType,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct Gardener {
    steps: usize,
    pos: (i32,i32),
}

impl Gardener {
    fn new(m: (i32,i32)) -> Gardener {
        Gardener{
            steps: 0,
            pos: m,
        }
    }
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
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Grid {
    rows: Vec<Vec<char>>,
    row_size: i32,
    col_size: i32,
    row_len: i32,
    col_len: i32,
    start: (i32,i32),
}

impl Grid {
    fn new(lines: &Vec<String>) -> Grid {
        let r = lines.iter().map(|x| x.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
        let r_len = r.len() as i32;
        let c_len = r[0].len() as i32;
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
        Grid{ rows: r, row_size: r_len-1, col_size: c_len-1, row_len: r_len, col_len: c_len, start: start }
    }

    fn cache_print(&self, cache: &HashMap<(i32,i32), usize>) -> () {
        for i in 0..self.row_len {
            for j in 0..self.col_len {
                let val = match cache.get(&(i,j)) {
                    None => {
                        print!(" # ");
                    },
                    Some(x) => {
                        print!(" {:02}", x);
                    },
                };
            }
            println!("");
        }
    }

    fn next_chain(&self, g: (i32,i32)) -> Vec<(i32,i32)> {
        // take a step in every possible direction
        let (x,y) = g;
        let mut ret = Vec::new();
        for pos in [(x+1,y),(x-1,y),(x,y-1),(x,y+1)] {
            //println!("examining {},{} as {},{}", pos.0, pos.1, xx, yy);
            if pos.0 < 0 || pos.0 > self.row_size || pos.1 < 0 || pos.1 > self.col_size || self.rows[pos.0 as usize][pos.1 as usize] == '#' {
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
        // cache is (pos, 0 or 1)
        let mut cache = HashMap::from([(self.start.clone(), 0)]);
        let mut waves = BinaryHeap::from([Gardener::new(self.start.clone())]);
        let mut cur_steps = 0;
        let mut min_steps = 99999;

        //let mut min_path_sum = None;
        //let mut num_steps = 0;

        // do center
        while !waves.is_empty() {
            let g = waves.pop().unwrap();
            if g.steps % 1000 == 0 {
                println!("steps: {}", g.steps);
            }
            /*if pos.0.rem_euclid(self.row_size) == 0 || pos.1.rem_euclid(self.col_size) == 0 {
                // on an edge
                continue;
            }*/
            for p in self.next_chain(g.pos) {
                if cache.get(&p) == None {
                    let steps = g.steps+1;
                    cache.insert(p.clone(), steps);
                    waves.push(Gardener{pos: p, steps: steps});
                }
            }
        }
        println!("center:");
        self.cache_print(&cache);

        // do top grid
        let mut cache_top = HashMap::new();
        let mut positions = cache.iter().filter(|x| x.0.0 == 0).collect::<Vec<_>>();
        let min_steps_top = positions.iter().fold(usize::MAX, |a,(_,x)| a.min(**x));
        for (pos,steps) in positions.into_iter() {
            waves.push(Gardener{pos: (self.row_len, pos.1), steps: steps-min_steps_top});
        }
        while !waves.is_empty() {
            let g = waves.pop().unwrap();
            for p in self.next_chain(g.pos) {
                if cache_top.get(&p) == None {
                    let steps = g.steps+1;
                    cache_top.insert(p.clone(), steps);
                    waves.push(Gardener{pos: p, steps: steps});
                }
            }
        }
        let mut min_next_top = cache_top.iter().filter(|x| x.0.0 == 0).fold(usize::MAX, |a,(_,x)| a.min(*x));
        let mut min_next_top_corners = (
            cache_top.get(&(0,0)).unwrap(),
            cache_top.get(&(0,self.col_size)).unwrap()
        );
        println!("top: {}", min_steps_top);
        self.cache_print(&cache_top);

        // do bottom grid
        let mut cache_bottom = HashMap::new();
        positions = cache.iter().filter(|(k,_)| k.0 == self.row_size).collect::<Vec<_>>();
        let min_steps_bottom = positions.iter().fold(usize::MAX, |a,(_,x)| a.min(**x));
        for (pos,steps) in positions.into_iter() {
            waves.push(Gardener{pos: (-1, pos.1), steps: steps-min_steps_bottom});
        }
        while !waves.is_empty() {
            let g = waves.pop().unwrap();
            for p in self.next_chain(g.pos) {
                if cache_bottom.get(&p) == None {
                    let steps = g.steps+1;
                    cache_bottom.insert(p.clone(), steps);
                    waves.push(Gardener{pos: p, steps: steps});
                }
            }
        }
        let mut min_next_bottom = cache_bottom.iter().filter(|(k,_)| k.0 == self.row_size).fold(usize::MAX, |a,(_,x)| a.min(*x));
        let mut min_next_bottom_corners = (
            cache_bottom.get(&(self.row_size,0)).unwrap(),
            cache_bottom.get(&(self.row_size,self.col_size)).unwrap()
        );
        println!("bottom: {}", min_steps_bottom);
        self.cache_print(&cache_bottom);

        // do left grid
        let mut cache_left = HashMap::new();
        positions = cache.iter().filter(|(k,_)| k.1 == 0).collect::<Vec<_>>();
        let min_steps_left = positions.iter().fold(usize::MAX, |a,(_,x)| a.min(**x));
        for (pos,steps) in positions.into_iter() {
            waves.push(Gardener{pos: (pos.0, self.col_len), steps: steps-min_steps_left});
        }
        while !waves.is_empty() {
            let g = waves.pop().unwrap();
            for p in self.next_chain(g.pos) {
                if cache_left.get(&p) == None {
                    let steps = g.steps+1;
                    cache_left.insert(p.clone(), steps);
                    waves.push(Gardener{pos: p, steps: steps});
                }
            }
        }
        let mut min_next_left = cache_left.iter().filter(|(k,_)| k.1 == 0).fold(usize::MAX, |a,(_,x)| a.min(*x));
        let mut min_next_left_corners = (
            cache_left.get(&(0,0)).unwrap(),
            cache_left.get(&(self.row_size,0)).unwrap()
        );
        println!("left: {}", min_steps_left);
        self.cache_print(&cache_left);

        // do right grid
        let mut cache_right = HashMap::new();
        positions = cache.iter().filter(|(k,_)| k.1 == self.col_size).collect::<Vec<_>>();
        let min_steps_right = positions.iter().fold(usize::MAX, |a,(_,x)| a.min(**x));
        for (pos,steps) in positions.into_iter() {
            waves.push(Gardener{pos: (pos.0, -1), steps: steps-min_steps_right});
        }
        while !waves.is_empty() {
            let g = waves.pop().unwrap();
            for p in self.next_chain(g.pos) {
                if cache_right.get(&p) == None {
                    let steps = g.steps+1;
                    cache_right.insert(p.clone(), steps);
                    waves.push(Gardener{pos: p, steps: steps});
                }
            }
        }
        let mut min_next_right = cache_right.iter().filter(|(k,_)| k.1 == self.col_size).fold(usize::MAX, |a,(_,x)| a.min(*x));
        let mut min_next_right_corners = (
            cache_right.get(&(0,self.col_size)).unwrap(),
            cache_right.get(&(self.row_size,self.col_size)).unwrap()
        );
        println!("right: {}", min_steps_right);
        self.cache_print(&cache_right);

        // do top right corner
        let min_steps_topright = cache.get(&(0,self.col_size)).unwrap() + 1;
        let mut cache_topright = HashMap::from([((self.row_size, 0), 1)]);
        waves.push(Gardener{pos: (self.row_size, 0), steps: 1});
        while !waves.is_empty() {
            let g = waves.pop().unwrap();
            for p in self.next_chain(g.pos) {
                if cache_topright.get(&p) == None {
                    let steps = g.steps+1;
                    cache_topright.insert(p.clone(), steps);
                    waves.push(Gardener{pos: p, steps: steps});
                }
            }
        }
        let max_topright_steps = cache_topright.iter().fold(0, |a,(_,x)| a.max(*x));
        let min_next_topright_corner = *cache_topright.get(&(0,self.col_size)).unwrap()+1;
        println!("topright: {}", min_steps_topright);
        self.cache_print(&cache_topright);

        // do top left corner
        let min_steps_topleft = cache.get(&(0,0)).unwrap() + 1;
        let mut cache_topleft = HashMap::from([((self.row_size, self.col_size), 1)]);
        waves.push(Gardener{pos: (self.row_size, self.col_size), steps: 1});
        while !waves.is_empty() {
            let g = waves.pop().unwrap();
            for p in self.next_chain(g.pos) {
                if cache_topleft.get(&p) == None {
                    let steps = g.steps+1;
                    cache_topleft.insert(p.clone(), steps);
                    waves.push(Gardener{pos: p, steps: steps});
                }
            }
        }
        let max_topleft_steps = cache_topleft.iter().fold(0, |a,(_,x)| a.max(*x));
        let min_next_topleft_corner = *cache_topleft.get(&(0,0)).unwrap()+1;
        println!("topleft: {}", min_steps_topleft);
        self.cache_print(&cache_topleft);

        // do bottom right corner
        let min_steps_bottomright = cache.get(&(self.row_size,self.col_size)).unwrap() + 1;
        let mut cache_bottomright = HashMap::from([((0, 0), 1)]);
        waves.push(Gardener{pos: (0, 0), steps: 1});
        while !waves.is_empty() {
            let g = waves.pop().unwrap();
            for p in self.next_chain(g.pos) {
                if cache_bottomright.get(&p) == None {
                    let steps = g.steps+1;
                    cache_bottomright.insert(p.clone(), steps);
                    waves.push(Gardener{pos: p, steps: steps});
                }
            }
        }
        let max_bottomright_steps = cache_bottomright.iter().fold(0, |a,(_,x)| a.max(*x));
        let min_next_bottomright_corner = *cache_bottomright.get(&(self.row_size,self.col_size)).unwrap()+1;
        println!("bottomright: {}", min_steps_bottomright);
        self.cache_print(&cache_bottomright);

        // do bottom left corner
        let min_steps_bottomleft = cache.get(&(self.row_size,0)).unwrap() + 1;
        let mut cache_bottomleft = HashMap::from([((0, self.col_size), 1)]);
        waves.push(Gardener{pos: (0, self.col_size), steps: 1});
        while !waves.is_empty() {
            let g = waves.pop().unwrap();
            for p in self.next_chain(g.pos) {
                if cache_bottomleft.get(&p) == None {
                    let steps = g.steps+1;
                    cache_bottomleft.insert(p.clone(), steps);
                    waves.push(Gardener{pos: p, steps: steps});
                }
            }
        }
        let max_bottomleft_steps = cache_bottomleft.iter().fold(0, |a,(_,x)| a.max(*x));
        let min_next_bottomleft_corner = *cache_bottomleft.get(&(self.row_size,0)).unwrap()+1;
        println!("bottomleft: {} {}", min_steps_bottomleft, min_next_bottomleft_corner);
        self.cache_print(&cache_bottomleft);

        // now calculate steps and plots
        let mut ret = 0;

        // center
        let center_even_odd = n_steps % 2;
        ret += cache.iter().filter(|(_,x)| **x <= n_steps && *x%2 == center_even_odd).count();
        println!("adding {} plots from center", ret);

        let mut plot_waves = Vec::new();
        if n_steps > min_steps_top  {
            plot_waves.push(PlotMove{steps: min_steps_top, plot: PlotType::Top});
        }
        if n_steps > min_steps_bottom {
            plot_waves.push(PlotMove{steps: min_steps_bottom, plot: PlotType::Bottom});
        }
        if n_steps > min_steps_right {
            plot_waves.push(PlotMove{steps: min_steps_right, plot: PlotType::Right});
        }
        if n_steps > min_steps_left {
            plot_waves.push(PlotMove{steps: min_steps_left, plot: PlotType::Left});
        }
        if n_steps > min_steps_topright {
            plot_waves.push(PlotMove{steps: min_steps_topright, plot: PlotType::TopRight});
        }
        if n_steps > min_steps_bottomright {
            plot_waves.push(PlotMove{steps: min_steps_bottomright, plot: PlotType::BottomRight});
        }
        if n_steps > min_steps_topleft {
            plot_waves.push(PlotMove{steps: min_steps_topleft, plot: PlotType::TopLeft});
        }
        if n_steps > min_steps_bottomleft {
            plot_waves.push(PlotMove{steps: min_steps_bottomleft, plot: PlotType::BottomLeft});
        }
        while let Some(p) = plot_waves.pop() {
            let remaining_steps = n_steps - p.steps;
            let even_odd = remaining_steps % 2;
            println!("processing {:?}, remaining steps={}, even_odd={}", p.plot, remaining_steps, even_odd);
            let r = match p.plot {
                PlotType::Top => {
                    let r = cache_top.iter().filter(|(_,x)| **x <= remaining_steps && *x%2 == even_odd).count();
                    if remaining_steps > *min_next_top_corners.0+1 {
                        plot_waves.push(PlotMove{steps: p.steps + *min_next_top_corners.0 + 1, plot: PlotType::TopLeft});
                    }
                    if remaining_steps > *min_next_top_corners.1+1 {
                        plot_waves.push(PlotMove{steps: p.steps + *min_next_top_corners.1 + 1, plot: PlotType::TopRight});
                    }
                    if remaining_steps > min_next_top {
                        plot_waves.push(PlotMove{steps: p.steps + min_next_top, plot: PlotType::Top});

                        let positions = cache_top.into_iter().filter(|x| x.0.0 == 0).collect::<Vec<_>>();
                        cache_top = HashMap::new();
                        let min_steps_top = positions.iter().fold(usize::MAX, |a,(_,x)| a.min(*x));
                        for (pos,steps) in positions.into_iter() {
                            waves.push(Gardener{pos: (self.row_len, pos.1), steps: steps-min_steps_top});
                        }
                        while !waves.is_empty() {
                            let g = waves.pop().unwrap();
                            for p in self.next_chain(g.pos) {
                                if cache_top.get(&p) == None {
                                    let steps = g.steps+1;
                                    cache_top.insert(p.clone(), steps);
                                    waves.push(Gardener{pos: p, steps: steps});
                                }
                            }
                        }
                        min_next_top = cache_top.iter().filter(|x| x.0.0 == 0).fold(usize::MAX, |a,(_,x)| a.min(*x));
                        min_next_top_corners = (
                            cache_top.get(&(0,0)).unwrap(),
                            cache_top.get(&(0,self.col_size)).unwrap()
                        );
                        self.cache_print(&cache_top);
                    }
                    r
                },
                PlotType::Bottom => {
                    let r = cache_bottom.iter().filter(|(_,x)| **x <= remaining_steps && *x%2 == even_odd).count();
                    if remaining_steps > *min_next_bottom_corners.0+1 {
                        plot_waves.push(PlotMove{steps: p.steps + *min_next_bottom_corners.0 + 1, plot: PlotType::BottomLeft});
                    }
                    if remaining_steps > *min_next_bottom_corners.1+1 {
                        plot_waves.push(PlotMove{steps: p.steps + *min_next_bottom_corners.1 + 1, plot: PlotType::BottomRight});
                    }
                    if remaining_steps > min_next_bottom {
                        plot_waves.push(PlotMove{steps: p.steps + min_next_bottom, plot: PlotType::Bottom});

                        let positions = cache_bottom.into_iter().filter(|(k,_)| k.0 == self.row_size).collect::<Vec<_>>();
                        cache_bottom = HashMap::new();
                        let min_steps_bottom = positions.iter().fold(usize::MAX, |a,(_,x)| a.min(*x));
                        for (pos,steps) in positions.into_iter() {
                            waves.push(Gardener{pos: (-1, pos.1), steps: steps-min_steps_bottom});
                        }
                        while !waves.is_empty() {
                            let g = waves.pop().unwrap();
                            for p in self.next_chain(g.pos) {
                                if cache_bottom.get(&p) == None {
                                    let steps = g.steps+1;
                                    cache_bottom.insert(p.clone(), steps);
                                    waves.push(Gardener{pos: p, steps: steps});
                                }
                            }
                        }
                        min_next_bottom = cache_bottom.iter().filter(|(k,_)| k.0 == self.row_size).fold(usize::MAX, |a,(_,x)| a.min(*x));
                        min_next_bottom_corners = (
                            cache_bottom.get(&(self.row_size,0)).unwrap(),
                            cache_bottom.get(&(self.row_size,self.col_size)).unwrap()
                        );
                        self.cache_print(&cache_bottom);
                    }
                    r
                },
                PlotType::Left => {
                    let r = cache_left.iter().filter(|(_,x)| **x <= remaining_steps && *x%2 == even_odd).count();
                    if remaining_steps > *min_next_left_corners.0+1 {
                        plot_waves.push(PlotMove{steps: p.steps + *min_next_left_corners.0 + 1, plot: PlotType::TopLeft});
                    }
                    if remaining_steps > *min_next_left_corners.1+1 {
                        plot_waves.push(PlotMove{steps: p.steps + *min_next_left_corners.1 + 1, plot: PlotType::BottomLeft});
                    }
                    if remaining_steps > min_next_left {
                        plot_waves.push(PlotMove{steps: p.steps + min_next_left, plot: PlotType::Left});

                        let positions = cache_left.into_iter().filter(|(k,_)| k.1 == 0).collect::<Vec<_>>();
                        cache_left = HashMap::new();
                        let min_steps_left = positions.iter().fold(usize::MAX, |a,(_,x)| a.min(*x));
                        for (pos,steps) in positions.into_iter() {
                            waves.push(Gardener{pos: (pos.0, self.col_len), steps: steps-min_steps_left});
                        }
                        while !waves.is_empty() {
                            let g = waves.pop().unwrap();
                            for p in self.next_chain(g.pos) {
                                if cache_left.get(&p) == None {
                                    let steps = g.steps+1;
                                    cache_left.insert(p.clone(), steps);
                                    waves.push(Gardener{pos: p, steps: steps});
                                }
                            }
                        }
                        min_next_left = cache_left.iter().filter(|(k,_)| k.1 == 0).fold(usize::MAX, |a,(_,x)| a.min(*x));
                        min_next_left_corners = (
                            cache_left.get(&(0,0)).unwrap(),
                            cache_left.get(&(self.row_size,0)).unwrap()
                        );
                        self.cache_print(&cache_left);
                    }
                    r
                },
                PlotType::Right => {
                    println!("min_next_right_corners = {:?}", min_next_right_corners);
                    let r = cache_right.iter().filter(|(_,x)| **x <= remaining_steps && *x%2 == even_odd).count();
                    if remaining_steps > *min_next_right_corners.0+1 {
                        plot_waves.push(PlotMove{steps: p.steps + *min_next_right_corners.0 + 1, plot: PlotType::TopRight});
                    }
                    if remaining_steps > *min_next_right_corners.1+1 {
                        plot_waves.push(PlotMove{steps: p.steps + *min_next_right_corners.1 + 1, plot: PlotType::BottomRight});
                    }
                    if remaining_steps > min_next_right {
                        plot_waves.push(PlotMove{steps: p.steps + min_next_right, plot: PlotType::Right});

                        let positions = cache_right.into_iter().filter(|(k,_)| k.1 == self.col_size).collect::<Vec<_>>();
                        cache_right = HashMap::new();
                        let min_steps_right = positions.iter().fold(usize::MAX, |a,(_,x)| a.min(*x));
                        for (pos,steps) in positions.into_iter() {
                            waves.push(Gardener{pos: (pos.0, -1), steps: steps-min_steps_right});
                        }
                        while !waves.is_empty() {
                            let g = waves.pop().unwrap();
                            for p in self.next_chain(g.pos) {
                                if cache_right.get(&p) == None {
                                    let steps = g.steps+1;
                                    cache_right.insert(p.clone(), steps);
                                    waves.push(Gardener{pos: p, steps: steps});
                                }
                            }
                        }
                        min_next_right = cache_right.iter().filter(|(k,_)| k.1 == self.col_size).fold(usize::MAX, |a,(_,x)| a.min(*x));
                        min_next_right_corners = (
                            cache_right.get(&(0,self.col_size)).unwrap(),
                            cache_right.get(&(self.row_size,self.col_size)).unwrap()
                        );
                        self.cache_print(&cache_right);
                    }
                    r
                },
                PlotType::TopRight => {
                    if remaining_steps > min_next_topright_corner {
                        plot_waves.push(PlotMove{steps: p.steps + min_next_topright_corner, plot: PlotType::TopRight});
                    }
                    cache_topright.iter().filter(|(_,x)| **x <= remaining_steps && *x%2 == even_odd).count()
                },
                PlotType::TopLeft => {
                    if remaining_steps > min_next_topleft_corner {
                        plot_waves.push(PlotMove{steps: p.steps + min_next_topleft_corner, plot: PlotType::TopLeft});
                    }
                    cache_topleft.iter().filter(|(_,x)| **x <= remaining_steps && *x%2 == even_odd).count()
                },
                PlotType::BottomRight => {
                    if remaining_steps > min_next_bottomright_corner {
                        plot_waves.push(PlotMove{steps: p.steps + min_next_bottomright_corner, plot: PlotType::BottomRight});
                    }
                    cache_topright.iter().filter(|(_,x)| **x <= remaining_steps && *x%2 == even_odd).count()
                },
                PlotType::BottomLeft => {
                    if remaining_steps > min_next_bottomleft_corner {
                        plot_waves.push(PlotMove{steps: p.steps + min_next_bottomleft_corner, plot: PlotType::BottomLeft});
                    }
                    cache_topleft.iter().filter(|(_,x)| **x <= remaining_steps && *x%2 == even_odd).count()
                },
            };
            println!("adding {} plots", r);
            ret += r;
        }
        ret
    }
}



fn main() {
    let lines = read_lines("input");
    let grid = Grid::new(&lines);
    println!("Options: {}", grid.get_n_steps(26501365));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modulo() {
        let a: i32 = -3;
        let b = 4;
        assert_eq!(a.rem_euclid(b), 1);
    }

    #[test]
    fn test_6() {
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
    #[test]
    fn test_10() {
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
        assert_eq!(grid.get_n_steps(10), 50);
    }
    #[test]
    fn test_12() {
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
        assert_eq!(grid.get_n_steps(12), 74);
    }
    #[test]
    fn test_14() {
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
        assert_eq!(grid.get_n_steps(14), 99);
    }
    #[test]
    fn test_22() {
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
        assert_eq!(grid.get_n_steps(20), 212);
    }
    //#[test]
    fn test_50() {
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
        assert_eq!(grid.get_n_steps(50), 1594);
    }
    //#[test]
    fn test_100() {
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
        assert_eq!(grid.get_n_steps(100), 6536);
    }
    //#[test]
    fn test_500() {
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
        assert_eq!(grid.get_n_steps(500), 167004);
    }
    //#[test]
    fn test_1000() {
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
        assert_eq!(grid.get_n_steps(1000), 668697);
    }
    //#[test]
    fn test_5000() {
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
        assert_eq!(grid.get_n_steps(5000), 16733044);
    }
}
