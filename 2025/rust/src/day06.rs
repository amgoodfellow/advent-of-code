use regex::{Captures, Regex};
use std::fs;
use std::ops::Range;
use std::path::Path;

fn split_lines_with(filename: impl AsRef<Path>) -> (Vec<Vec<usize>>, Vec<String>) {
    let (num_lines, op_lines): (Vec<String>, Vec<String>) = fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .partition(|l| !l.contains("+"));

    let numbers = num_lines
        .iter()
        .map(|line| {
            line.split_whitespace()
                .map(|n| n.parse::<usize>().expect("not a number"))
                .collect::<Vec<usize>>()
        })
        .collect();

    let operations = op_lines[0].split_whitespace().map(str::to_owned).collect();

    (numbers, operations)
}

fn part_one((numbers, operators): (Vec<Vec<usize>>, Vec<String>)) -> usize {
    let mut totals = 0;
    for j in 0..numbers[0].len() {
        let mut columns = vec![];
        for i in 0..numbers.len() {
            columns.push(numbers[i][j]);
        }
        totals += match operators[j].clone() {
            val if val == "*".to_string() => columns.iter().product::<usize>(),
            _ => columns.iter().sum(),
        };
    }
    totals
}

fn part_two_reader(filename: impl AsRef<Path>) -> (Vec<Vec<String>>, Vec<String>) {
    let (num_lines, op_lines): (Vec<String>, Vec<String>) = fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .partition(|l| !l.contains("+"));

    let numbers = num_lines
        .iter()
        .map(|line| {
            line.split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<String>>()
        })
        .collect();

    let operations = op_lines[0].split_whitespace().map(str::to_owned).collect();

    (numbers, operations)
}

fn part_two_reader_two(filename: impl AsRef<Path>) -> usize {
    let (num_lines, op_lines): (Vec<String>, Vec<String>) = fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .partition(|l| !l.contains("+"));

    let re = Regex::new(r"([\*|\+]\s+)").unwrap();
    let operators: Vec<Vec<char>> = re
        .find_iter(&op_lines[0])
        .map(|mat| {
            let str_match = mat.as_str();
            str_match
                .chars()
                .into_iter()
                .take(str_match.len() - 1)
                .collect()
        })
        .collect();

    let numbers = num_lines
        .iter()
        .map(|line| {
            let line_chars: Vec<char> = line.chars().collect();
            let mut total_index = 0;
            let mut row = vec![];

            for column in operators.clone() {
                let current_length = column.len();
                let chunk = line_chars[total_index..current_length + total_index]
                    .iter()
                    .map(|c| c.clone())
                    .collect::<Vec<char>>();
                row.push(chunk);
                total_index += current_length + 1;
            }
            row
        })
        .collect::<Vec<Vec<Vec<char>>>>();
    // WORKIN ON IT
    // for line in numbers:
    // [['6', '4', ' '], [' ', '5', '1'], ['3', '2', '8'], ['1', '2', '3']]
    // [['2', '3', ' '], ['3', '8', '7'], ['6', '4', ' '], [' ', '4', '5']]
    // [['3', '1', '4'], ['2', '1', '5'], ['9', '8', ' '], [' ', ' ', '6']]

    let mut total = 0;
    for number_index in 0..numbers[0].len() {
        let mut things_to_add = vec![];
        for line_index in 0..numbers.len() {
            things_to_add.push(numbers[line_index][number_index].clone());
        }
        let mut numbers = vec![];

        for x in 0..things_to_add[0].len() {
            let mut char_num = vec![];
            for y in 0..things_to_add.len() {
                char_num.push(things_to_add[y][x]);
            }
            let number = char_num
                .iter()
                .filter(|c| c.is_digit(10))
                .collect::<String>()
                .parse::<usize>()
                .expect("Not a number");
            numbers.push(number);
        }

        total += match operators[number_index].contains(&'*') {
            true => numbers.iter().product::<usize>(),
            false => numbers.iter().sum(),
        };
    }

    total
}

fn part_two((numbers, operators): (Vec<Vec<String>>, Vec<String>)) -> usize {
    let mut totals = 0;
    for j in (0..numbers[0].len()).rev() {
        let mut columns = vec![];
        for i in 0..numbers.len() {
            columns.push(numbers[i][j].clone());
        }

        let longest_string = columns
            .iter()
            .max_by(|a, b| a.len().cmp(&b.len()))
            .expect("no such string")
            .len();
        let new_columns: Vec<Vec<char>> = columns
            .into_iter()
            .map(|mut num| {
                let length = num.len();
                num.push_str(&"0".repeat(longest_string - length));
                num
            })
            .map(|num| num.chars().collect())
            .collect();

        let mut actual_numbers = vec![];
        // lost in the sauce at this point
        for x in (0..new_columns[0].len()).rev() {
            let mut new_new_columns = vec![];
            for y in 0..new_columns.len() {
                new_new_columns.push(new_columns[y][x]);
            }
            let individual_num = new_new_columns
                .iter()
                .collect::<String>()
                .parse()
                .expect("not a num");

            actual_numbers.push(individual_num);
        }
        println!("{:?}", actual_numbers);

        totals += match operators[j].clone() {
            val if val == "*".to_string() => actual_numbers.iter().product::<usize>(),
            _ => actual_numbers.iter().sum(),
        };
    }
    totals
}

fn main() {
    // let input = split_lines_with("./input.txt");
    // println!("{:?}", input);
    // println!("{:?}", part_one(input));
    let input_two = part_two_reader_two("./input.txt");
    println!("{:?}", input_two);
}
