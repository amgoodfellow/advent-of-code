use std::path::Path;

use regex::Regex;

fn lines_from(filename: impl AsRef<Path>) -> Vec<String> {
    std::fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn part_one(input: Vec<String>) -> usize {
    let re = Regex::new(r"(\d+)-(\d+),(\d+)-(\d+)").unwrap();

    input
        .iter()
        .map(|line| {
            if let Some(cap) = re.captures(line) {
                let first = (
                    cap[1].parse::<usize>().expect("Ah"),
                    cap[2].parse::<usize>().expect("Ah"),
                );
                let second = (
                    cap[3].parse::<usize>().expect("Ah"),
                    cap[4].parse::<usize>().expect("Ah"),
                );

                //
                if (first.0 >= second.0 && first.1 <= second.1)
                    || (second.0 >= first.0 && second.1 <= first.1)
                {
                    return 1;
                }
                return 0;
            }
            0
        })
        .reduce()
        .sum()
}

fn part_two(input: Vec<String>) -> usize {
    let re = Regex::new(r"(\d+)-(\d+),(\d+)-(\d+)").unwrap();

    input
        .iter()
        .map(|line| {
            if let Some(cap) = re.captures(line) {
                let first = (
                    cap[1].parse::<usize>().expect("Ah"),
                    cap[2].parse::<usize>().expect("Ah"),
                );
                let second = (
                    cap[3].parse::<usize>().expect("Ah"),
                    cap[4].parse::<usize>().expect("Ah"),
                );

                if (first.0 >= second.0 && first.0 <= second.1) // If the first left is within the second range
                    || (first.1 >= second.0 && first.1 <= second.1)// If the first right is within the second range
                    || (second.0 >= first.0 && second.0 <= first.1) // second right is within first range
                    || (second.1 >= first.0 && second.1 <= first.1)
                // second left is within first range
                {
                    return 1;
                }
            }
            0
        })
        .sum()
}

fn main() {
    //println!("Hello, world!");
    println!("{}", part_one(lines_from("../input/puzzle")));
    println!("{}", part_two(lines_from("../input/puzzle")));
}

#[test]
fn part_one_test() {
    assert_eq!(2, part_one(lines_from("../input/sample")));
}

#[test]
fn part_two_test() {
    assert_eq!(4, part_two(lines_from("../input/sample")));
}
