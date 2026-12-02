use std::fs::read_to_string;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

static DIST_MAP: &str = "roygbvroygbv";
fn dist_to_next(cur: char, next: char) -> usize {
    DIST_MAP.split_once(cur).unwrap().1.find(next).unwrap() + 1
}

fn distance(lines: &Vec<String>) -> usize {
    let instructions = lines.iter()
                            .filter(|line| !line.is_empty())
                            .next().unwrap().chars();
    let mut place = 'r';
    let mut moves = 0;
    for i in instructions {
        //println!("place {}, moving to {}", place, i);
        let d = dist_to_next(place, i);
        //println!("  dist {}", d);
        moves += d;
        place = i;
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
obbvb
".lines().map(String::from).collect();

        let d = distance(&sample);
        assert_eq!(d, 16);
    }

    #[test]
    fn test_1() {
        let sample: Vec<String> = "
roygbv
".lines().map(String::from).collect();

        let d = distance(&sample);
        assert_eq!(d, 11);
    }

    #[test]
    fn test_2() {
        let sample: Vec<String> = "
vbgyor
".lines().map(String::from).collect();

        let d = distance(&sample);
        assert_eq!(d, 30);
    }

    #[test]
    fn test_3() {
        let sample: Vec<String> = "
vvvvvv
".lines().map(String::from).collect();

        let d = distance(&sample);
        assert_eq!(d, 35);
    }
}
