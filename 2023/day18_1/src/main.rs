use std::fs::read_to_string;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

fn ray_tracing(vertexes: &Vec<(i64,i64)>) -> i64 {
    // do ray tracing for each point in the bounding box
    // start at (i,0) and count crossings until reaching point
    let minrow = *vertexes.iter().map(|(x,_y)| x).min().unwrap();
    let mincol = *vertexes.iter().map(|(_x,y)| y).min().unwrap();
    let maxrow = *vertexes.iter().map(|(x,_y)| x).max().unwrap();
    let maxcol = *vertexes.iter().map(|(_x,y)| y).max().unwrap();
    println!("row: {} to {}; col: {} to {}", minrow,maxrow,mincol,maxcol);
    let mut ret = 0;
    let mut debug = vec![vec![false; (mincol.abs() + maxcol) as usize+1]; (minrow.abs() + maxrow) as usize+1];
    for i in minrow..=maxrow {
        for j in mincol..=maxcol {
            println!("testing ({}, {})", i,j);
            let mut crossings = false;
            for v in 1..vertexes.len() {
                let v1 = vertexes[v-1];
                let v2 = vertexes[v];
                //println!("scanning {:?} and {:?}", v1, v2);
                if i == v1.0 && i == v2.0 {
                    if j >= v1.1 && j <= v2.1 || j >= v2.1 && j <= v1.1 {
                        println!("in horizontal line");
                        crossings = true;
                        break;
                    }/* else if (j > v1.1) != (j > v2.1) {
                        println!("through horizontal line");
                        crossings = !crossings;
                    }*/
                } else if (i >= v1.0 && i < v2.0) || (i >= v2.0 && i < v1.0) {
                    //print!("second if - ");
                    if j == v1.1 && j == v2.1 {
                        println!("in vertical line");
                        crossings = true;
                        break;
                    } else if j >= v1.1 && j >= v2.1 {
                        //print!("crossing");
                        crossings = !crossings;
                    }
                    //println!("");
                }
            }
            if crossings {
                println!("crossings: true");
                ret += 1;
                debug[(i + minrow.abs()) as usize][(j + mincol.abs()) as usize] = true;
            }
        }
    }
    let mut ret2 = 0;
    for row in debug.iter() {
        for col in row.iter() {
            if *col {
                print!("#");
                ret2 += 1;
            } else {
                print!(".");
            }
        }
        println!("");
    }
    println!("ret2={}", ret2);
    ret
}


type Instruction = (char, i64);

#[derive(Debug, Clone, Eq, PartialEq)]
struct Lagoon {
    instructions: Vec<Instruction>,
}

impl Lagoon {
    fn new(lines: &Vec<String>) -> Lagoon {
        let mut insts = Vec::new();
        for line in lines.iter() {
            let parts = line.split_whitespace().collect::<Vec<_>>();
            if parts.len() != 3 {
                continue
            }
            insts.push((parts[0].chars().next().unwrap(), parts[1].parse::<i64>().unwrap()));
        }
        Lagoon{instructions: insts}
    }

    fn get_area(&self) -> i64 {
        let mut vertexes = vec![(0,0)];
        let mut pos = (0,0);
        let mut perimeter = 0;
        let mut extra = 1;
        for inst in self.instructions.iter() {
            perimeter += inst.1;
            pos = match inst.0 {
                'R' => (pos.0, pos.1 + inst.1),
                'L' => (pos.0, pos.1 - inst.1),
                'U' => (pos.0 - inst.1, pos.1),
                'D' => (pos.0 + inst.1, pos.1),
                _ => panic!("bad direction"),
            };
            vertexes.push(pos);
        }
        //println!("vertexes: {:?}", vertexes);
        println!("perimeter={}", perimeter);
        let mut numerator = 0;
        for i in 1..vertexes.len() {
            numerator += vertexes[i-1].0 * vertexes[i].1 - vertexes[i].0 * vertexes[i-1].1;
        }
        let area = (numerator / 2).abs();
        println!("area={}", area);

        ray_tracing(&vertexes)
    }
}


fn main() {
    let lines = read_lines("input");
    let dig = Lagoon::new(&lines);
    println!("area: {}", dig.get_area());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_tracing() {
        let v = vec![(0,0),(0,2),(2,2),(2,0),(0,0)];
        assert_eq!(ray_tracing(&v), 9);
    }

    #[test]
    fn test_ray_tracing_concave() {
        let v = vec![(0,0),(0,3),(1,3),(1,2),(3,2),(3,3),(4,3),(4,0),(0,0)];
        assert_eq!(ray_tracing(&v), 19);
    }

    #[test]
    fn test_ray_tracing_finger() {
        let v = vec![(0,0),(0,2),(2,2),(2,4),(1,4),(1,6),(3,6),(3,0),(0,0)];
        assert_eq!(ray_tracing(&v), 23);
    }

    #[test]
    fn test_basic() {
        let sample: Vec<String> = "R 6 (#70c710)
D 5 (#0dc571)
L 2 (#5713f0)
D 2 (#d2c081)
R 2 (#59c680)
D 2 (#411b91)
L 5 (#8ceee2)
U 2 (#caa173)
L 1 (#1b58a2)
U 2 (#caa171)
R 2 (#7807d2)
U 3 (#a77fa3)
L 2 (#015232)
U 2 (#7a21e3)
".lines().map(String::from).collect();

        let dig = Lagoon::new(&sample);
        assert_eq!(dig.get_area(), 62);
    }
}