use std::path::Path;

fn lines_from(filename: impl AsRef<Path>) -> Vec<String> {
    std::fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn part_one() -> String {
    let mut stacks: Vec<Vec<char>> = vec![vec![]; 10];
    let mut parsing_picture = true;

    for line in lines_from("../input/puzzle") {
        if line == "" {
            parsing_picture = false;
            for i in 0..stacks.len() {
                stacks[i].reverse();
            }
            continue;
        }

        if parsing_picture {
            if !line.contains("[") {
                continue;
            }
            let a = line.chars().collect::<Vec<char>>();
            let columns: Vec<&[char]> = a.chunks(4).collect();
            for (index, value) in columns.iter().enumerate() {
                if let Some(label) = value.get(1) {
                    if !(label == &' ') {
                        stacks[index].push(*label);
                    }
                }
            }
        } else {
            // [amount, from, to]
            let instructions: Vec<usize> = line
                .split_ascii_whitespace()
                .filter_map(|word| word.parse::<usize>().ok())
                .collect();

            let amount = instructions[0];
            let from = instructions[1] - 1;
            let to = instructions[2] - 1;

            for _ in 0..amount {
                let crt = stacks[from].pop();
                if crt.is_some() {
                    stacks[to].push(crt.unwrap());
                }
            }
        }
    }

    stacks.into_iter().filter_map(|mut l| l.pop()).collect()
}

fn part_two() -> String {
    let mut stacks: Vec<Vec<char>> = vec![vec![]; 10];
    let mut parsing_picture = true;

    for line in lines_from("../input/puzzle") {
        if line == "" {
            parsing_picture = false;
            for i in 0..stacks.len() {
                stacks[i].reverse();
            }
            continue;
        }

        if parsing_picture {
            if !line.contains("[") {
                continue;
            }
            let a = line.chars().collect::<Vec<char>>();
            let columns: Vec<&[char]> = a.chunks(4).collect();
            for (index, value) in columns.iter().enumerate() {
                if let Some(label) = value.get(1) {
                    if !(label == &' ') {
                        stacks[index].push(*label);
                    }
                }
            }
        } else {
            // [amount, from, to]
            let instructions: Vec<usize> = line
                .split_ascii_whitespace()
                .filter_map(|word| word.parse::<usize>().ok())
                .collect();

            let amount = instructions[0];
            let from = instructions[1] - 1;
            let to = instructions[2] - 1;

            let mut temp = vec![];
            for _ in 0..amount {
                if let Some(crt) = stacks[from].pop() {
                    temp.push(crt);
                }
            }
            for _ in 0..temp.len() {
                stacks[to].push(temp.pop().unwrap());
            }
        }
    }

    stacks.into_iter().filter_map(|mut l| l.pop()).collect()
}

fn main() {
    println!("{:?}", part_one());
    println!("{:?}", part_two());
}

#[test]
fn part_one_test() {
    assert_eq!("CMZ", part_one());
}

#[test]
fn part_two_test() {
    assert_eq!("MCD", part_two());
}
