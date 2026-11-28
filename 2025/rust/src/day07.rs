use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;

fn split_lines_with(filename: impl AsRef<Path>) -> Vec<Vec<char>> {
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|l| l.chars().map(|c| if c == 'S' { '|' } else { c }).collect())
        .collect()
}

fn part_one(mut input: Vec<Vec<char>>) -> usize {
    let mut tachyon_splits = 0;
    let length = input.len();

    for j in 1..length {
        for i in 0..input[0].len() {
            if input[j - 1][i] == '|' {
                if input[j][i] == '^' {
                    input[j][i - 1] = '|';
                    input[j][i + 1] = '|';
                    tachyon_splits += 1;
                } else {
                    input[j][i] = '|';
                }
            }
        }
    }
    tachyon_splits
}

fn part_two_dfs(mut input: Vec<Vec<char>>) -> usize {
    let mut stack = VecDeque::new();
    let length = input[0].len();
    let mut possibilities = 0;

    stack.push_back((0, input[0].len() / 2));

    while let Some((j, i)) = stack.pop_front() {
        if j >= length {
            possibilities += 1;
        } else if input[j][i] == '^' {
            stack.push_front((j + 1, i - 1));
            stack.push_front((j + 1, i + 1));
        } else {
            stack.push_front((j + 1, i))
        }
    }

    possibilities
}

fn part_two_sum(input: Vec<Vec<char>>) -> usize {
    println!("running sum method");
    let length = input.len();

    let mut new_input = input
        .into_iter()
        .map(|line| line.into_iter().map(|c| c.to_string()).collect())
        .collect::<Vec<Vec<String>>>();

    for j in 1..length {
        for i in 0..new_input[0].len() {
            if new_input[j - 1][i].contains("|") {
                let tachyon_count = new_input[j - 1][i].matches("|").count();
                if new_input[j][i] == "^" {
                    new_input[j][i - 1] += &"|".repeat(tachyon_count);
                    new_input[j][i + 1] += &"|".repeat(tachyon_count);
                } else {
                    new_input[j][i] += &"|".repeat(tachyon_count);
                }
            }
        }
    }

    let last_row = new_input.last().expect("Something crazy happened");
    last_row.iter().map(|s| s.matches("|").count()).sum()
}

fn part_two_sum_smart(mut input: Vec<Vec<char>>) -> usize {
    let length = input.len();
    let width = input[0].len();
    let mut sums = vec![vec![0; width]; length];
    sums[0][width / 2] = 1;

    for j in 1..length {
        for i in 0..input[0].len() {
            if input[j - 1][i] == '|' {
                //let tachyon_count = new_input[j - 1][i].matches("|").count();
                let tachyon_count = sums[j - 1][i];
                if input[j][i] == '^' {
                    sums[j][i - 1] += tachyon_count;
                    sums[j][i + 1] += tachyon_count;
                    input[j][i - 1] = '|';
                    input[j][i + 1] = '|';
                } else {
                    sums[j][i] += sums[j - 1][i];
                    input[j][i] = '|';
                }
            }
        }
    }

    sums.last().expect("sums array malformed").iter().sum()
}

fn main() {
    let input = split_lines_with("./input.txt");
    println!("{:?}", input);
    println!("{:?}", part_two_sum_smart(input));
}
