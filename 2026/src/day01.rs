use crate::util;
use std::collections::HashMap;
use std::path::Path;

pub fn part_one(filename: impl AsRef<Path>) -> usize {
    let input = util::split_lines_into::<usize>(filename);
    let mut counts: HashMap<usize, usize> = HashMap::with_capacity(input.len());

    for e in input {
        counts.entry(e).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut tuple_list = counts.into_iter().collect::<Vec<(usize, usize)>>();
    tuple_list.sort_by(|a, b| b.1.cmp(&a.1));
    tuple_list.into_iter().take(3).map(|(a, _)| a).product()
}

pub fn part_two(filename: impl AsRef<Path>) -> usize {
    let input = util::split_lines_into::<usize>(filename);
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for e in input {
        counts.entry(e).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut tuple_list = counts.into_iter().collect::<Vec<(usize, usize)>>();
    tuple_list.sort_by(|a, b| a.1.cmp(&b.1));
    tuple_list.into_iter().take(3).map(|(a, _)| a).product()
}
