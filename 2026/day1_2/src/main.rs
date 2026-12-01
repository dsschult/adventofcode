use std::fs::read_to_string;
//use std::iter::zip;
use counter::Counter;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

fn least_common(list: &Vec<String>, n: usize) -> Vec<u32> {
    let counter = list.iter()
                      .filter(|line| !line.is_empty())
                      .map(|x| x.parse::<u32>().unwrap())
                      .collect::<Counter<_>>();
    let c = counter.most_common();
    //println!("common: {:?}", c);
    c.into_iter().rev().take(n).map(|(x, _)| x).collect()
}


fn main() {
    let lines = read_lines("input");
    let common = least_common(&lines, 3);
    println!("Numbers: {:?}", common);
    println!("Result: {}", common.into_iter().reduce(|x, n| x*n).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_6() {
        let sample: Vec<String> = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
".lines().map(String::from).collect();

        let common = least_common(&sample, 3);
        assert_eq!(common, vec![55, 45, 78]);
    }
}
