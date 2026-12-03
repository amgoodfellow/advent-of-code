use std::collections::HashMap;
use std::iter;

pub fn part_one(pattern: &str) -> usize {
    let instructions: Vec<char> = iter::once('r').chain(pattern.chars()).collect();
    let waypoint_options = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut distances = HashMap::new();
    for index in 0..waypoint_options.len() {
        for next in 0..waypoint_options.len() {
            let distance = {
                if next < index {
                    6 - (index - next)
                } else if next > index {
                    next - index
                } else {
                    6
                }
            };
            distances.insert((waypoint_options[index], waypoint_options[next]), distance);
        }
    }

    instructions
        .windows(2)
        .filter_map(|pair| distances.get(&(pair[0], pair[1])))
        .sum()
}

pub fn part_two(pattern: &str) -> usize {
    let mut instructions: Vec<char> = iter::once('r').chain(pattern.chars()).collect();
    let waypoint_options = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let sorting_helper =
        HashMap::from([('r', 1), ('o', 6), ('y', 5), ('g', 4), ('b', 3), ('v', 2)]);
    instructions.sort_by_key(|k| sorting_helper.get(k).unwrap());

    let mut distances = HashMap::new();
    for index in 0..waypoint_options.len() {
        for next in 0..waypoint_options.len() {
            let distance = {
                if next < index {
                    6 - (index - next)
                } else if next > index {
                    next - index
                } else {
                    6
                }
            };
            distances.insert((waypoint_options[index], waypoint_options[next]), distance);
        }
    }

    instructions
        .windows(2)
        .filter_map(|pair| distances.get(&(pair[0], pair[1])))
        .sum()
}

#[test]
fn part_one_test() {
    let one = part_one("roygbv");
    let two = part_one("vbgyor");
    let three = part_one("vvvvvv");
    assert_eq!(11, one);
    assert_eq!(30, two);
    assert_eq!(35, three);
}

#[test]
fn part_two_test() {
    let one = part_two("vrvbvg");
    let two = part_two("groovyyoyo");
    let three = part_two("roygbvroygbvroygbv");
    assert_eq!(33, one);
    assert_eq!(55, two);
    assert_eq!(103, three);
}
