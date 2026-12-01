use std::fs;
use std::str::FromStr;
use std::path::Path;
use std::fmt::Debug;
use std::collections::HashMap;

fn split_lines_into<T: FromStr>(filename: impl AsRef<Path>) -> Vec<T> where <T as FromStr>::Err: Debug {
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| {
          line.parse::<T>().unwrap()
        })
        .collect()
}

fn part_one() -> usize {
   let list = split_lines_into::<usize>("./puzzle.txt");
   let mut counts : HashMap<usize, usize> = HashMap::new();
   for e in list {
     counts.entry(e).and_modify(|x| *x += 1).or_insert(1);
   }
   let mut sorted = counts.into_iter().collect::<Vec<(usize, usize)>>();
   sorted.sort_by(|a, b| b.1.cmp(&a.1));
   sorted.into_iter().take(3).map(|(a, b)| a).product()
}

fn part_two() -> usize {
   let list = split_lines_into::<usize>("./puzzle.txt");
   let mut counts : HashMap<usize, usize> = HashMap::new();
   for e in list {
     counts.entry(e).and_modify(|x| *x += 1).or_insert(1);
   }
   let mut sorted = counts.into_iter().collect::<Vec<(usize, usize)>>();
   sorted.sort_by(|a, b| a.1.cmp(&b.1));
   sorted.into_iter().take(3).map(|(a, b)| a).product()
}

fn main() {
   println!("{}",part_one());
   println!("{}",part_two());
}
