use std::fs::read_to_string;
use log::{debug, info, warn};
use std::collections::HashSet;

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

#[derive(Debug)]
struct Graph {
    edges: Vec<Vec<Val>>,
}

impl Graph {
    fn new() -> Self {
        Self{ edges: Vec::new() }
    }

    fn add_edge(&mut self, src: Val, dest: Val) {
        if usize::from(src) >= self.edges.len() {
            self.edges.resize_with((src + 100).into(), Vec::new);
        }
        if usize::from(dest) >= self.edges.len() {
            self.edges.resize_with((dest + 100).into(), Vec::new);
        }
        self.edges[usize::from(src)].push(dest);
        self.edges[usize::from(dest)].push(src);
    }

    fn neighbors(&self, src: Val) -> &Vec<Val> {
        &self.edges[usize::from(src)]
    }

    fn len(&self) -> Val {
        // val of highest edge
        self.edges.iter().enumerate().filter(|(_,x)| !x.is_empty()).map(|(i,_)| i).max().unwrap().try_into().unwrap()
    }
}

fn find_center(lines: &Vec<String>) -> Val {
    let instructions = Instructions::new(lines);

    let mut graph = Graph::new();
    for inst in instructions.insts.iter() {
        debug!("adding inst {:?}", inst);
        for dest in inst.connections.iter() {
            graph.add_edge(inst.id, *dest);
        }
    }
    info!("{} nodes added", graph.len());

    // now find the corners
    let mut pos: Vec<Val> = graph.edges.iter().enumerate().filter(|(_,x)| x.len() == 2).map(|(i,_)| i.try_into().unwrap()).collect();
    if pos.len() != 4 {
        panic!("invalid number of corners");
    }

    // now move from corners to center
    let mut seen = vec![false; (graph.len()+1).into()];
    loop {
        info!("now examining pos {:?}", pos);
        let mut new_pos = HashSet::new();
        for n in pos.iter() {
            let i = usize::from(*n);
            if !seen[i] {
                seen[i] = true;
                new_pos.extend(graph.neighbors(*n).iter().filter(|x| !seen[usize::from(**x)]));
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

fn main() {
    let _ = env_logger::init();
    let lines = read_lines("input");
    let center = find_center(&lines);
    println!("Center: {}", center);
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
        assert_eq!(find_center(&sample), 6);
    }
}
