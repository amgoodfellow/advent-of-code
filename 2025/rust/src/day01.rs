use regex::Regex;
use std::fs;
use std::path::Path;

fn split_lines_with(filename: impl AsRef<Path>, re: Regex) -> Vec<(String, i32)> {
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| {
            let a = re.captures(line).unwrap();
            let (_, [direction, amount]) = a.extract();
            (direction.to_string(), amount.parse().expect("not a number"))
        })
        .collect()
}

fn part_one(input: Vec<(String, i32)>) -> i32 {
    let mut position = 50;
    let mut count = 0;

    for turn in input {
        let amount = match turn.0.as_str() {
            "L" => -turn.1,
            _ => turn.1,
        };
        position += amount;
        position %= 100;
        if position == 0 {
            count += 1;
        }
    }
    count
}

fn count_spins(current: i32, direction: &str, amount: i32) -> (i32, i32) {
    let adjusted_amount = match direction {
        "L" => -amount,
        _ => amount,
    };

    let raw_position = current + adjusted_amount;
    let mut clicks = (raw_position / 100).abs();
    if raw_position == 0 {
        clicks += 1;
    }
    if raw_position < 0 && current > 0 {
        clicks += 1;
    }

    let sanitized_position = raw_position.rem_euclid(100);

    (sanitized_position, clicks)
}

fn part_two(input: Vec<(String, i32)>) -> i32 {
    let mut position = 50;
    let mut count = 0;

    for turn in input {
        let (new_position, step_count) = count_spins(position, &turn.0, turn.1);
        position = new_position;
        count += step_count;
    }

    count
}

pub fn run_day() {
    let re = Regex::new(r"(?<direction>L|R)(?<amount>\d+)").unwrap();
    let input = split_lines_with("./inputs/day01.txt", re);

    println!("Part one: {}", part_one(input.clone()));
    println!("Part two: {}", part_two(input));
}
