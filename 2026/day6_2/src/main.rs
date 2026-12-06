use std::fs::read_to_string;
use log::{debug, info, warn};
use std::fmt;
use std::collections::HashSet;
use std::collections::HashMap;
use std::collections::VecDeque;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

type Val = u16;


#[derive(Debug, PartialEq)]
struct Inst {
    id: Val,
    connections: Vec<Val>
}

impl Inst {
    fn new(line: &str) -> Self {
        let (id, conn) = line.split_once('-').unwrap();
        Self{
            id: id.parse().unwrap(),
            connections: conn.split(',').map(|x| x.parse().unwrap()).collect()
        }
    }
}

struct Instructions {
    insts: Vec<Inst>
}

impl Instructions {
    fn new(lines: &Vec<String>) -> Self {
        Self{ insts: lines.join(" ").split_whitespace().map(|x| Inst::new(x)).collect() }
    }
}

#[derive(Clone, Debug)]
struct Graph {
    edges: Vec<Vec<Val>>,
}

impl Graph {
    fn new() -> Self {
        Self{ edges: Vec::new() }
    }

    fn from_instructions(instructions: &Instructions) -> Self {
        let mut graph = Self::new();
        for inst in instructions.insts.iter() {
            debug!("adding inst {:?}", inst);
            for dest in inst.connections.iter() {
                graph.add_edge(inst.id, *dest);
            }
        }
        graph
    }

    fn add_edge(&mut self, src: Val, dest: Val) {
        if usize::from(src) >= self.edges.len() {
            self.edges.resize_with((src + 100).into(), Vec::new);
        }
        if usize::from(dest) >= self.edges.len() {
            self.edges.resize_with((dest + 100).into(), Vec::new);
        }
        if !self.edges[usize::from(src)].iter().any(|x| *x == dest) {
            self.edges[usize::from(src)].push(dest);
        }
        if !self.edges[usize::from(dest)].iter().any(|x| *x == src) {
            self.edges[usize::from(dest)].push(src);
        }
    }

    fn neighbors(&self, src: Val) -> &Vec<Val> {
        &self.edges[usize::from(src)]
    }

    fn len(&self) -> Val {
        // val of highest edge
        self.edges.iter().enumerate().filter(|(_,x)| !x.is_empty()).map(|(i,_)| i).max().unwrap().try_into().unwrap()
    }

    fn find_corners(&self) -> Vec<Val> {
        // now find the corners
        let pos: Vec<Val> = self.edges.iter().enumerate().filter(|(_,x)| x.len() == 2).map(|(i,_)| i.try_into().unwrap()).collect();
        if pos.len() != 4 {
            panic!("invalid number of corners: {:?}", pos);
        }
        pos
    }

    fn find_center(&self) -> Val {
        // first find the corners
        let mut pos = self.find_corners();

        // now move from corners to center
        let mut seen = vec![false; (self.len()+1).into()];
        loop {
            info!("now examining pos {:?}", pos);
            let mut new_pos = HashSet::new();
            for n in pos.iter() {
                let i = usize::from(*n);
                if !seen[i] {
                    seen[i] = true;
                    new_pos.extend(self.neighbors(*n).iter().filter(|x| !seen[usize::from(**x)]));
                }
            }
            if new_pos.len() == 1 {
                return *new_pos.iter().next().unwrap();
            }
            if new_pos.is_empty() {
                panic!("ran out of nodes");
            }
            pos = new_pos.into_iter().collect();
        }
    }
}

#[derive(Copy, Clone, Ord, PartialOrd, PartialEq, Eq, Debug)]
struct Coord {
    x: i32,
    y: i32
}

impl Coord {
    fn right(&self) -> Self {
        Coord{ x: self.x, y: self.y+1 }
    }
    fn down(&self) -> Self {
        Coord{ x: self.x+1, y: self.y }
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({},{})", self.x, self.y)?;
        Ok(())
    }
}

struct Grid {
    graph: Graph,
    coord: HashMap<Val,Coord>
}

impl Grid {
    fn new() -> Self {
        Self {
            graph: Graph::new(),
            coord: HashMap::new()
        }
    }

    fn from_graph(g: Graph) -> Self {
        let mut grid = Self {
            graph: g,
            coord: HashMap::new(),
        };
        grid.generate_coords();
        grid
    }

    fn generate_coords(&mut self) {
        // start with a corner, put it at the top left
        let pos = self.graph.find_corners()[0];
        debug!("generate_coords. first corner is {}", pos);
        self.coord.insert(pos, Coord{x:0,y:0});
        let mut queue = VecDeque::from(vec![pos]);

        // now work our way down and right, to the other corner
        while !queue.is_empty() {
            let val = queue.pop_front().unwrap();
            debug!("working on {}", val);
            let cur_pos = self.coord.get(&val).unwrap().clone();
            let neighbors = self.graph.neighbors(val);

            // order the neighbors - None first, Some() second
            let mut n_coords: Vec<(Val, Option<Coord>)> = neighbors.iter().map(|x| (*x, self.coord.get(x).copied())).collect();
            n_coords.sort_by_key(|(v,x)| (x.clone(),*v));

            match n_coords.len() {
                2 => {
                    // corner
                    match (n_coords[0], n_coords[1]) {
                        ((v1, None), (v2, None)) => {
                            // this must be the top left corner
                            self.coord.insert(v1, cur_pos.down());
                            self.coord.insert(v2, cur_pos.right());
                            queue.push_back(v1);
                            queue.push_back(v2);
                        },
                        ((v1,None), (_,Some(pos))) if pos.x == cur_pos.x => {
                            // we're on the upper right corner
                            self.coord.insert(v1, cur_pos.down());
                            queue.push_back(v1);
                        },
                        ((v1,None), (_,Some(pos))) if pos.y == cur_pos.y => {
                            // we're on the bottom left corner
                            self.coord.insert(v1, cur_pos.right());
                            queue.push_back(v1);
                        },
                        ((_,Some(_)), (_,Some(_))) => {},
                        _ => panic!("unknown pattern")
                    }
                },
                3 => {
                    // side
                    match (n_coords[0], n_coords[1], n_coords[2]) {
                        ((v1, None), (v2, None), (_, Some(pos))) if pos.x == cur_pos.x => {
                            // we're on the top edge
                            if self.graph.neighbors(v1).len() == 4 {
                                // v1 is the inside
                                self.coord.insert(v1, cur_pos.down());
                                self.coord.insert(v2, cur_pos.right());
                            } else {
                                // v2 is inside
                                self.coord.insert(v1, cur_pos.right());
                                self.coord.insert(v2, cur_pos.down());
                            }
                            queue.push_back(v1);
                            queue.push_back(v2);
                        },
                        ((v1, None), (v2, None), (_, Some(pos))) if pos.y == cur_pos.y => {
                            // we're on the left edge
                            if self.graph.neighbors(v1).len() == 4 {
                                // v1 is the inside
                                self.coord.insert(v1, cur_pos.right());
                                self.coord.insert(v2, cur_pos.down());
                            } else {
                                // v2 is inside
                                self.coord.insert(v1, cur_pos.down());
                                self.coord.insert(v2, cur_pos.right());
                            }
                            queue.push_back(v1);
                            queue.push_back(v2);
                        },
                        ((v1, None), (v2, Some(pos1)), (v3, Some(pos2))) => {
                            if self.graph.neighbors(v2).len() == 4 {
                                if pos2.x == cur_pos.x {
                                    // We're on the bottom edge
                                    self.coord.insert(v1, cur_pos.right());
                                } else {
                                    // We're on the right edge
                                    self.coord.insert(v1, cur_pos.down());
                                }
                            } else {
                                if pos1.x == cur_pos.x {
                                    // We're on the bottom edge
                                    self.coord.insert(v1, cur_pos.right());
                                } else {
                                    // We're on the right edge
                                    self.coord.insert(v1, cur_pos.down());
                                }
                            }
                            queue.push_back(v1);
                        },
                        ((_,Some(_)), (_,Some(_)), (_,Some(_))) => {},
                        _ => panic!("unknown pattern")
                    }
                },
                4 => {
                    // we're in the center
                    match (n_coords[0], n_coords[1], n_coords[2], n_coords[3]) {
                        ((v1, None), (v2, None), (v3, Some(pos1)), (_, Some(pos2))) => {
                            if self.graph.neighbors(v1).iter().filter(|x| **x != val).any(|x| {
                                self.graph.neighbors(*x).iter().any(|x| *x == v3)
                            }) {
                                // v1 is closer to v3
                                if pos1.x == cur_pos.x {
                                    // v3 is to the left, so v1 is down
                                    self.coord.insert(v1, cur_pos.down());
                                    self.coord.insert(v2, cur_pos.right());
                                } else {
                                    // v3 is above, so v1 is right
                                    self.coord.insert(v1, cur_pos.right());
                                    self.coord.insert(v2, cur_pos.down());
                                }
                            } else {
                                // v1 is closer to v4
                                if pos2.x == cur_pos.x {
                                    // v4 is to the left, so v1 is down
                                    self.coord.insert(v1, cur_pos.down());
                                    self.coord.insert(v2, cur_pos.right());
                                } else {
                                    // v4 is above, so v1 is right
                                    self.coord.insert(v1, cur_pos.right());
                                    self.coord.insert(v2, cur_pos.down());
                                }
                            }
                            queue.push_back(v1);
                            queue.push_back(v2);
                        },
                        ((v1, None), (_, Some(pos)), (v3, Some(pos1)), (_, Some(pos2))) => {
                            if self.graph.neighbors(v1).iter().filter(|x| **x != val).any(|x| {
                                self.graph.neighbors(*x).iter().any(|x| *x == v3)
                            }) {
                                // v1 is closer to v3
                                if pos1.x == cur_pos.x {
                                    // v3 is to the left, so v1 is down
                                    self.coord.insert(v1, cur_pos.down());
                                } else {
                                    // v3 is above, so v1 is right
                                    self.coord.insert(v1, cur_pos.right());
                                }
                            } else {
                                // v1 is closer to v4
                                if pos2.x == cur_pos.x {
                                    // v4 is to the left, so v1 is down
                                    self.coord.insert(v1, cur_pos.down());
                                } else {
                                    // v4 is above, so v1 is right
                                    self.coord.insert(v1, cur_pos.right());
                                }
                            }
                            queue.push_back(v1);
                        },
                        ((_,Some(_)), (_,Some(_)), (_,Some(_)), (_,Some(_))) => {},
                        x => {
                            println!("{:?}", x);
                            panic!("unknown pattern")
                        }
                    }
                },
                _ => panic!("wrong number of neighbors")
            };
        }
    }

    fn update(&mut self, positions: Vec<(Val, Coord)>) {
        // rotate or translate grid to match positions
        for _ in 0..3 {
            let mut change = false;
            for (i,(v,c)) in positions.iter().enumerate() {
                debug!("Grid: {}", self);
                info!("trying to match val {} at position {}", v, c);
                let pos = self.coord.get(v).unwrap();
                info!("  existing position is {}", pos);

                let (move_x, move_y) = (c.x - pos.x, c.y - pos.y);
                if move_x == 0 && move_y == 0 {
                    info!("  no transform necessary");
                    continue;
                }

                // try translation
                if !(move_x == 0 && move_y == 0) {
                    info!("  try translating ({},{})", move_x, move_y);
                    let mut new = HashMap::new();
                    for (v2,c2) in self.coord.iter() {
                        new.insert(*v2, Coord{x: c2.x+move_x, y: c2.y+move_y});
                    }
                    if positions[..i+1].iter().all(|(v,c)| new.get(v).unwrap() == c) {
                        info!("  translation successful");
                        self.coord = new;
                        change = true;
                        continue;
                    }
                }

                // try vertical flip + vertical translation
                if move_x != 0 {
                    let (min_x,max_x) = self.coord.iter().fold((i32::MAX, i32::MIN), |(min,max),(_,c)| (min.min(c.x),max.max(c.x)));
                    let move_x = c.x - (max_x + max_x - pos.x);
                    info!("  try vertical flip with translation {}", move_x);
                    let mut new = HashMap::new();
                    for (v2,c2) in self.coord.iter() {
                        new.insert(*v2, Coord{x: (max_x + max_x - c2.x) + move_x, y: c2.y.clone() });
                    }
                    if positions[..i+1].iter().all(|(v,c)| new.get(v).unwrap() == c) {
                        info!("  flip successful");
                        self.coord = new;
                        change = true;
                        continue;
                    }
                }

                // try horizontal flip + horizontal translation
                if move_y != 0 {
                    let (min_y,max_y) = self.coord.iter().fold((i32::MAX, i32::MIN), |(min,max),(_,c)| (min.min(c.y),max.max(c.y)));
                    let move_y = c.y - (max_y + max_y - pos.y);
                    info!("  try horizontal flip with translation {}", move_y);
                    let mut new = HashMap::new();
                    for (v2,c2) in self.coord.iter() {
                        new.insert(*v2, Coord{x: c2.x.clone(), y: (max_y + max_y - c2.y) + move_y});
                    }
                    if positions[..i+1].iter().all(|(v,c)| new.get(v).unwrap() == c) {
                        info!("  flip successful");
                        self.coord = new;
                        change = true;
                        continue;
                    }
                }

                // try rotation up to 3 times
                let mut new = self.coord.clone();
                let mut change2 = false;
                for rot_index in 0..3 {
                    info!("  try rotation {} CCW", rot_index*90);
                    // point we're rotating around
                    let (min_x,min_y) = new.iter().fold((i32::MAX, i32::MAX), |(x,y),(_,c)| (x.min(c.x),y.min(c.y)));
                    // first rotation
                    for (_,c2) in new.iter_mut() {
                        let tmp_x = min_x - (c2.y - min_y);
                        c2.y = min_y + (c2.x - min_x);
                        c2.x = tmp_x;
                    }
                    debug!("  after rot: {}", Grid{graph: self.graph.clone(), coord: new.clone()});
                    // first translation
                    let pos = new.get(v).unwrap();
                    let (move_x, move_y) = (c.x - pos.x, c.y - pos.y);
                    debug!("  with trans: ({},{})", move_x, move_y);
                    for (_,c2) in new.iter_mut() {
                        c2.x = c2.x + move_x;
                        c2.y = c2.y + move_y;
                    }
                    debug!("  after rot+trans: {}", Grid{graph: self.graph.clone(), coord: new.clone()});
                    // check
                    if positions[..i+1].iter().all(|(v,c)| new.get(v).unwrap() == c) {
                        change2 = true;
                        break;
                    }
                }
                if change2 {
                    info!("  rotate successful");
                    self.coord = new;
                    change = true;
                    continue;
                }

                warn!("  failed to match");
                change = true;
            }
            if !change {
                info!("positions are matched!");
                return;
            }
        }
        panic!("position matching failed!");
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (min_x, min_y, max_x, max_y) = self.coord.iter().fold((i32::MAX, i32::MAX, i32::MIN, i32::MIN), |(x1,y1,x2,y2),(_,c)| (x1.min(c.x), y1.min(c.y), x2.max(c.x), y2.max(c.y)));
        let mut matrix: Vec<Vec<Val>> = vec![vec![0; (max_y-min_y+1).try_into().unwrap()]; (max_x-min_x+1).try_into().unwrap()];
        for (v,c) in self.coord.iter() {
            matrix[(c.x-min_x) as usize][(c.y-min_y) as usize] = *v;
        }
        let digits = self.graph.edges.len().checked_ilog10().unwrap_or(0) as usize;
        writeln!(f, "starts at ({},{})", min_x, min_y)?;
        for (i, row) in matrix.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            for (j, item) in row.iter().enumerate() {
                if j > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{:>digits$}", item)?;
            }
        }
        Ok(())
    }
}

fn calc(lines: &Vec<String>) -> Coord {
    let instructions = Instructions::new(lines);
    let graph = Graph::from_instructions(&instructions);
    info!("{} nodes added", graph.len());

    let mut grid = Grid::from_graph(graph);
    grid.update(vec![(1,Coord{x:47,y:30}),(2,Coord{x:29,y:59}),(3,Coord{x:56,y:35})]);

    println!("grid: {}", grid);
    grid.coord.get(&2026).unwrap().clone()
}

fn main() {
    let _ = env_logger::init();
    let lines = read_lines("input");
    let ret = calc(&lines);
    println!("Coords of (2026): {}", ret);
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
        let insts = Instructions::new(&vec!["7-8".to_string()]).insts;

        assert_eq!(insts[0].id, 7);
        assert_eq!(insts[0].connections, vec![8]);
    }

    #[test]
    fn grid() {
        init_logger();
        let sample: Vec<String> = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
".lines().map(String::from).collect();
        /* grid:
            4--9--2
            |  |  |
            1--6--5
            |  |  |
            3--8--7
        */
        
        let instructions = Instructions::new(&sample);
        let graph = Graph::from_instructions(&instructions);
        assert_eq!(graph.find_center(), 6);
    }

    #[test]
    fn grid2() {
        init_logger();
        let sample: Vec<String> = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
".lines().map(String::from).collect();
        /* grid:
            4--9--2
            |  |  |
            1--6--5
            |  |  |
            3--8--7
        */
        
        let instructions = Instructions::new(&sample);
        let graph = Graph::from_instructions(&instructions);
        let mut grid = Grid::from_graph(graph);
        println!("grid: {}", grid);
        grid.update(vec![(1,Coord{x:11,y:20}),(2,Coord{x:10,y:22}),(3,Coord{x:12,y:20})]);
        assert_eq!(*grid.coord.get(&7).unwrap(), Coord{x:12,y:22});
    }

    #[test]
    fn grid3() {
        init_logger();
        let sample: Vec<String> = "
7-8,5,12,15
6-9,8
1-4,6
5-7,6,2,11
9-2,4
3-1,8
8-3,7,14
2-5,10
11-10,12,5
12-16,11,7
13-3
14-13,8,15
15-7,16
".lines().map(String::from).collect();
        /* grid:
            4--9--2-10
            |  |  |
            1--6--5-11
            |  |  |
            3--8--7-12
            |
            13-14-15-16
        */
        
        let instructions = Instructions::new(&sample);
        let graph = Graph::from_instructions(&instructions);
        let mut grid = Grid::from_graph(graph);
        println!("grid: {}", grid);
        grid.update(vec![(1,Coord{x:3,y:4}),(2,Coord{x:4,y:2}),(16,Coord{x:1,y:1})]);
        assert_eq!(*grid.coord.get(&7).unwrap(), Coord{x:2,y:2});
    }
}
