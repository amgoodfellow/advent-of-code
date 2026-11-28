use std::fs;
use std::path::Path;

fn split_lines_with(filename: impl AsRef<Path>) -> Vec<Vec<char>> {
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn part_one(mut input: Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for i in 0..input.len() {
        for j in 0..input[i].len() {
            if input[i][j].clone() == '@' {
                if count_neighbors(&input, (i, j)) < 4 {
                    input[i][j] = 'x';
                    count += 1
                }
            }
        }
    }
    println!("{:?}", input);
    count
}

fn count_neighbors(input: &Vec<Vec<char>>, coordinates: (usize, usize)) -> usize {
    let (i, j) = coordinates;
    let mut neighbors = vec![];
    for new_i in i.checked_sub(1).unwrap_or(i)..=(i + 1) {
        for new_j in j.checked_sub(1).unwrap_or(j)..=(j + 1) {
            if (new_i, new_j) == coordinates {
                continue;
            }
            neighbors.push(input.get(new_i).map(|r| r.get(new_j)));
        }
    }

    neighbors
        .iter()
        .filter(|e| {
            let element = e.flatten().unwrap_or(&'.');
            element == &'@' || element == &'x'
        })
        .count()
}

fn part_two(mut input: Vec<Vec<char>>) -> usize {
    let mut old_count = 1;
    let mut count = 0;
    while old_count != count {
        old_count = count;
        for i in 0..input.len() {
            for j in 0..input[i].len() {
                if input[i][j].clone() == '@' {
                    if count_neighbors(&input, (i, j)) < 4 {
                        input[i][j] = 'x';
                        count += 1
                    }
                }
            }
        }

        for i in 0..input.len() {
            for j in 0..input[i].len() {
                if input[i][j].clone() == 'x' {
                    input[i][j] = '.'
                }
            }
        }
    }

    count
}

fn main() {
    let input = split_lines_with("./input.txt");
    println!("{:?}", part_two(input));
}
