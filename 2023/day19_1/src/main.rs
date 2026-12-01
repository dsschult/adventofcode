use std::fs::read_to_string;
use std::collections::HashMap;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct XMAS {
    x: i64,
    m: i64,
    a: i64,
    s: i64,
}

impl XMAS {
    fn new(line: &str) -> XMAS {
        let parts = line.strip_prefix('{').unwrap().strip_suffix('}').unwrap().split(',').collect::<Vec<_>>();
        println!("parts: {:?}", parts);
        XMAS{
            x: parts[0].strip_prefix("x=").unwrap().parse::<i64>().unwrap(),
            m: parts[1].strip_prefix("m=").unwrap().parse::<i64>().unwrap(),
            a: parts[2].strip_prefix("a=").unwrap().parse::<i64>().unwrap(),
            s: parts[3].strip_prefix("s=").unwrap().parse::<i64>().unwrap()
        }
    }
}

#[derive(Debug)]
struct Puzzle<'a> {
    workflows: HashMap<&'a str, Vec<&'a str>>,
    parts: Vec<XMAS>
}

impl Puzzle<'_> {
    fn new(lines: &Vec<String>) -> Puzzle {
        let mut workflows = HashMap::new();
        let mut parts = Vec::new();
        let mut now_parts = false;
        for line in lines.iter() {
            if line.trim().is_empty() {
                now_parts = true;
                continue;
            }
            if now_parts {
                parts.push(XMAS::new(line));
            } else {
                let mut iter = line.split('{');
                let name = iter.next().unwrap();
                let workflow = iter.next().unwrap().strip_suffix('}').unwrap().split(',').collect::<Vec<_>>();
                workflows.insert(name, workflow);
            }
        }
        Puzzle{workflows: workflows, parts: parts}
    }

    fn run_workflows(&self) -> i64 {
        let mut ret = 0;
        for part in self.parts.iter() {
            let mut work = self.workflows.get("in");
            print!("part {:?}: in -> ", part);
            while work != None {
                for test in work.unwrap().iter() {
                    let mut iter = test.split(':');
                    let first = iter.next().unwrap();
                    match iter.next() {
                        None => {
                            if first == "A" {
                                println!("A");
                                ret += part.x + part.m + part.a + part.s;
                                work = None;
                                break;
                            } else if first == "R" {
                                println!("R");
                                work = None;
                                break;
                            } else {
                                work = self.workflows.get(first);
                                break;
                            }
                        },
                        Some(x) => {
                            let mut ch = first.chars();
                            let part_num = match ch.next().unwrap() {
                                'x' => part.x,
                                'm' => part.m,
                                'a' => part.a,
                                's' => part.s,
                                _ => panic!("unknown part type"),
                            };
                            let val = first[2..].parse::<i64>().unwrap();
                            let b = match ch.next().unwrap() {
                                '<' => part_num < val,
                                '>' => part_num > val,
                                _ => panic!("unknown part operator"),
                            };
                            if b {
                                if x == "A" {
                                    println!("A");
                                    ret += part.x + part.m + part.a + part.s;
                                    work = None;
                                } else if x == "R" {
                                    println!("R");
                                    work = None;
                                } else {
                                    print!("{} -> ", x);
                                    work = self.workflows.get(x);
                                }
                                break;
                            }
                        }
                    }
                }
            }
        }
        ret
    }
}

fn main() {
    let lines = read_lines("input");
    
    let p = Puzzle::new(&lines);
    println!("workflows: {}", p.run_workflows());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        let sample: Vec<String> = "px{a<2006:qkq,m>2090:A,rfg}
pv{a>1716:R,A}
lnx{m>1548:A,A}
rfg{s<537:gd,x>2440:R,A}
qs{s>3448:A,lnx}
qkq{x<1416:A,crn}
crn{x>2662:A,R}
in{s<1351:px,qqz}
qqz{s>2770:qs,m<1801:hdj,R}
gd{a>3333:R,R}
hdj{m>838:A,pv}

{x=787,m=2655,a=1222,s=2876}
{x=1679,m=44,a=2067,s=496}
{x=2036,m=264,a=79,s=2244}
{x=2461,m=1339,a=466,s=291}
{x=2127,m=1623,a=2188,s=1013}
".lines().map(String::from).collect();

        let p = Puzzle::new(&sample);
        assert_eq!(p.run_workflows(), 19114);
    }
}