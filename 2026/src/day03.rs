use crate::util;
use std::cmp::min;
use std::path::Path;

pub fn part_one(filename: impl AsRef<Path>) -> usize {
    let input: Vec<Vec<char>> = util::split_lines_with_fn(filename, |line| line.chars().collect());

    let mut sum = 0;
    for x in 0..input.len() {
        for y in 0..input[0].len() {
            if input[x][y] == '#' {
                // check for squares assuming current is top left
                let smallest_side_length = min(input.len() - x, input[0].len() - y);
                if smallest_side_length > 0 {
                    for n in 1..smallest_side_length {
                        let top_right = input[x + n][y];
                        let bottom_left = input[x][y + n];
                        let bottom_right = input[x + n][y + n];
                        match (top_right, bottom_left, bottom_right) {
                            ('#', '#', '#') => sum += 1,
                            _ => (),
                        }
                    }
                }
            }
        }
    }
    sum
}

pub fn part_two(filename: impl AsRef<Path>) -> usize {
    let input: Vec<Vec<char>> = util::split_lines_with_fn(filename, |line| line.chars().collect());

    let mut sum = 0;
    for x in 0..input.len() {
        for y in 0..input[0].len() {
            if input[x][y] == '#' {
                // check for squares assuming current is top left
                // increment y, then go down all of x, keeping track of delta_x, delta_y
                // use the same offsets to compute other relative positions

                for j in y + 1..input[x].len() {
                    for i in x..input.len() {
                        if input[i][j] == '#' {
                            let delta_x = j - y;
                            let delta_y = i - x;
                            if j < delta_y || y < delta_y {
                                continue;
                            }
                            let bottom_right =
                                input.get(i + delta_x).and_then(|v| v.get(j - delta_y));
                            let bottom_left =
                                input.get(x + delta_x).and_then(|v| v.get(y - delta_y));
                            match (bottom_left, bottom_right) {
                                (Some('#'), Some('#')) => sum += 1,
                                _ => (),
                            }
                        }
                    }
                }
            }
        }
    }
    sum
}

#[test]
fn part_one_test() {
    let sample = part_one("sample.txt");
    assert_eq!(91, sample);
}

#[test]
fn part_two_test() {
    let sample = part_two("sample.txt");
    assert_eq!(196, sample);
}
