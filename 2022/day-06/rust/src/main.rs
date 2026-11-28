use std::{collections::HashSet, path::Path};

fn line_from(filename: impl AsRef<Path>) -> String {
    std::fs::read_to_string(filename).unwrap()
}

fn part_one(input: String) -> Option<usize> {
    let marker = input
        .chars()
        .collect::<Vec<char>>()
        .windows(4)
        .map(|window| -> HashSet<char> { HashSet::from_iter(window.iter().cloned()) })
        .enumerate()
        .find(|(_, e)| e.len() == 4);

    if let Some((index, _)) = marker {
        return Some(index + 4);
    }

    None
}

fn part_two(input: String) -> Option<usize> {
    let message = input
        .chars()
        .collect::<Vec<char>>()
        .windows(14)
        .map(|window| -> HashSet<char> { HashSet::from_iter(window.iter().cloned()) })
        .enumerate()
        .find(|(_, e)| e.len() == 14);

    if let Some((index, _)) = message {
        return Some(index + 14);
    }

    None
}

fn main() {
    //println!("{:?}", part_one(line_from("../input/puzzle")));
    println!("{:?}", part_two(line_from("../input/puzzle")));
}
