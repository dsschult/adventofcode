use std::fs::read_to_string;
use std::collections::HashSet;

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
    //let mut debug = vec![vec![false; (mincol.abs() + maxcol) as usize+1]; (minrow.abs() + maxrow) as usize+1];
    for i in minrow..=maxrow {
        let j = maxcol;
        //println!("testing ({}, {})", i,j);
        let mut crossings = Vec::new();
        let mut lines = Vec::new();
        let mut area = 0;
        for v in 1..vertexes.len() {
            let v1 = vertexes[v-1];
            let v2 = vertexes[v];
            //println!("scanning {:?} and {:?}", v1, v2);
            if i == v1.0 && i == v2.0 {
                //let coord = if v1.0 <= v2.0 { v1.0 } else { v2.0 };
                //println!("horizontal line: {} {}", v1.1, v2.1);
                //area += (v1.1 - v2.1).abs()+1;
                lines.push(v1.1);
                lines.push(v2.1);
                //crossings.push((v1.1, Some(v2.1)));
            } else if (i >= v1.0 && i < v2.0) || (i >= v2.0 && i < v1.0)  {
            //} else if (i >= v1.0 && i <= v2.0) || (i >= v2.0 && i <= v1.0) {
                assert_eq!(v1.1, v2.1);
                crossings.push(v1.1);
            }
        }
        if lines.is_empty() {
            assert!(crossings.len() % 2 == 0);
            crossings.sort();
            for x in (0..crossings.len()).step_by(2) {
                let a = (crossings[x+1]-crossings[x]).abs()+1;
                //println!("adding crossings: {}", a);
                area += a;
            }
        } else {
            println!("need manual scan");
            lines.sort();
            for x in (0..lines.len()).step_by(2) {
                let a = (lines[x+1]-lines[x]).abs()+1;
                //println!("adding line: {}", a);
                area += a;
            }
            assert!(crossings.len() % 2 == 0);
            crossings.sort();
            for x in (0..crossings.len()).step_by(2) {
                let a = (crossings[x+1]-crossings[x]).abs()+1;
                //println!("adding crossings: {}", a);
                area += a;
                // don't double count
                for y in (0..lines.len()).step_by(2) {
                    if crossings[x] <= lines[y] && crossings[x+1] >= lines[y] {
                        if crossings[x+1] >= lines[y+1] {
                            //println!("ignore whole line");
                            area -= (lines[y+1]-lines[y]).abs()+1;
                        } else {
                            //println!("ignore partial line");
                            area -= (crossings[x+1]-lines[y]).abs()+1;
                        }
                    } else if lines[y] < crossings[x] && crossings[x] <= lines[y+1] && crossings[x+1] >= lines[y+1] {
                        println!("caught");
                        area -= (lines[y+1]-crossings[x]).abs()+1;
                    }
                }
            }
            /*
            for j in (*crossings.iter().min().unwrap())..=(*crossings.iter().max().unwrap()) {
                let mut inline = false;
                for x in (0..lines.len()).step_by(2) {
                    if j >= lines[x] && j <= lines[x+1] {
                        inline = true;
                        break;
                    }
                }
                if inline {
                    //println!("skipping line");
                    continue;
                }

                let mut crossing = false;
                for v in 1..vertexes.len() {
                    let v1 = vertexes[v-1];
                    let v2 = vertexes[v];
                    if i == v1.0 && i == v2.0 {
                        if j >= v1.1 && j <= v2.1 || j >= v2.1 && j <= v1.1 {
                            //println!("in horizontal line");
                            crossing = true;
                            break;
                        }/* else if (j > v1.1) != (j > v2.1) {
                            println!("through horizontal line");
                            crossing = !crossing;
                        }*/
                    } else if (i >= v1.0 && i < v2.0) || (i >= v2.0 && i < v1.0) {
                        //print!("second if - ");
                        if j == v1.1 && j == v2.1 {
                            //println!("in vertical line");
                            crossing = true;
                            break;
                        } else if j >= v1.1 && j >= v2.1 {
                            //print!("crossing");
                            crossing = !crossing;
                        }
                        //println!("");
                    }
                }
                if crossing {
                    area += 1;
                }
            }*/
        }
        if i%1000000 == 0 {
            println!("for {}, area={}", i, area);
        }
        ret += area;
    }
    /*let mut ret2 = 0;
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
    println!("ret2={}", ret2);*/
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
            println!("parts2: {:?}", parts[2]);
            let hex = parts[2][1..parts[2].len()-1].strip_prefix("#").unwrap();
            println!("hex: {:?}", hex);
            let dist = i64::from_str_radix(&hex[..5], 16).unwrap();
            let dir = match &hex[5..] {
                "0" => 'R',
                "1" => 'D',
                "2" => 'L',
                "3" => 'U',
                x => panic!("bad direction: {}", x),
            };
            //insts.push((parts[0].chars().next().unwrap(), parts[1].parse::<i64>().unwrap()));
            insts.push((dir,dist));
        }
        Lagoon{instructions: insts}
    }

    fn get_area(&self) -> i64 {
        let mut vertexes = vec![(0,0)];
        let mut pos = (0,0);
        let mut perimeter = 0;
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

    //#[test]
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
        assert_eq!(dig.get_area(), 952408144115);
    }
}