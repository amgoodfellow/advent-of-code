use regex::Regex;
use std::fs;
use std::path::Path;

fn split_lines_with(filename: impl AsRef<Path>, re: Regex) -> Vec<(u128, u128)> {
    fs::read_to_string(filename)
        .unwrap()
        .split(',')
        .map(|line| {
            let c = re.captures(line).unwrap();
            let (_, [a, b]) = c.extract();
            (
                a.parse().expect("Not a number (a)"),
                b.parse().expect("Not a number (b)"),
            )
        })
        .collect()
}

fn part_one(input: Vec<(u128, u128)>) -> u128 {
    let mut repeats = Vec::new();
    for ids in input {
        for x in ids.0..=ids.1 {
            let stringified_x = x.to_string();
            let (first, second) = stringified_x.split_at(stringified_x.len() / 2);
            if first == second {
                repeats.push(x);
            }
        }
    }
    repeats.iter().sum()
}

fn get_factors_of(x: usize) -> Vec<usize> {
    let mut i = 1;
    let mut factors = Vec::new();

    while i <= x / 2 {
        if x % i == 0 {
            factors.push(i)
        }
        i += 1;
    }

    factors
}

fn part_two(input: Vec<(u128, u128)>) -> u128 {
    let mut repeats = Vec::new();
    for ids in input {
        for x in ids.0..=ids.1 {
            let stringified_x = x.to_string();
            let (first, second) = stringified_x.split_at(stringified_x.len() / 2);
            if first == second {
                repeats.push(x);
                continue;
            }
            let windows = get_factors_of(stringified_x.len());
            for window in windows {
                let section = &stringified_x[0..window];
                let built_str = section.repeat(stringified_x.len() / window);
                if built_str == stringified_x {
                    repeats.push(x);
                    continue;
                }
            }
        }
    }
    println!("{:?}", repeats);
    repeats.iter().sum()
}

pub fn main() {
    let re = Regex::new(r"(?<left>\d+)-(?<right>\d+)").unwrap();
    let input = split_lines_with("./input.txt", re);

    //println!("{:?}", part_one(input));
    //println!("{:?}", part_two(input));

    println!("{:?}", part_two(vec![(1540540541, 824824827)]));
}
