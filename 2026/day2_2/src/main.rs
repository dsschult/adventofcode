use std::fs::read_to_string;
use counter::Counter;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

static DIST_MAP: &str = "roygbvroygbv";
fn get_next(cur: char) -> &'static str {
    &DIST_MAP.split_once(cur).unwrap().1[..6]
}

fn distance(lines: &Vec<String>) -> usize {
    let mut instructions = lines.iter()
                                .filter(|line| !line.is_empty())
                                .next().unwrap().chars()
                                .collect::<Counter<_>>();
    let mut place = 'r';
    let mut moves = 0;
    while !instructions.is_empty() {
        let next = get_next(place);
        //println!("place {}, next 6 chars {}", place, next);
        let count = next.chars().count();
        for (d,i) in (1..count+1).rev().zip(next.chars().rev()) {
            if instructions.contains_key(&i) {
                //println!("  contains {}, dist {}", i, d);
                moves += d;
                place = i;
                match instructions.get(&i) {
                    Some(v) if *v > 1 => {
                        instructions[&i] -= 1;
                    },
                    Some(v) if *v <= 1 => {
                        instructions.remove(&i);
                    }
                    _ => {}
                }
                break;
            }
        }
    }
    moves
}


fn main() {
    let lines = read_lines("input");
    let d = distance(&lines);
    println!("Distance: {}", d);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_0() {
        let sample: Vec<String> = "
rybryb
".lines().map(String::from).collect();

        let d = distance(&sample);
        assert_eq!(d, 32);
    }

    #[test]
    fn test_1() {
        let sample: Vec<String> = "
vrvbvg
".lines().map(String::from).collect();

        let d = distance(&sample);
        assert_eq!(d, 33);
    }

    #[test]
    fn test_2() {
        let sample: Vec<String> = "
groovyyoyo
".lines().map(String::from).collect();

        let d = distance(&sample);
        assert_eq!(d, 55);
    }

    #[test]
    fn test_3() {
        let sample: Vec<String> = "
roygbvroygbvroygbv
".lines().map(String::from).collect();

        let d = distance(&sample);
        assert_eq!(d, 103);
    }
}
