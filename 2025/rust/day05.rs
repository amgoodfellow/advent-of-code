use std::fs;
use std::ops::Range;
use std::path::Path;

fn split_lines_with(filename: impl AsRef<Path>) -> (Vec<Range<u64>>, Vec<u64>) {
    let (a, b): (Vec<String>, Vec<String>) = fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .partition(|l| l.contains("-"));

    let ranges = a
        .into_iter()
        .map(|r| {
            let parts: Vec<&str> = r.split("-").collect();
            Range {
                start: parts[0].parse().expect("Not a number - a"),
                end: parts[1].parse::<u64>().expect("Not a number - b") + 1,
            }
        })
        .collect();

    let ids = b
        .into_iter()
        .filter(|l| !l.is_empty())
        .map(|l| l.parse().expect("Not a number - id"))
        .collect();

    (ranges, ids)
}

fn part_one((ranges, ids): (Vec<Range<u64>>, Vec<u64>)) -> usize {
    let mut count = 0;
    for id in ids {
        for r in ranges.iter() {
            if r.contains(&id) {
                count += 1;
                break;
            }
        }
    }
    count
}

fn merge_or_none(r1: Range<u64>, r2: Range<u64>) -> Option<Range<u64>> {
    if r1.contains(&r2.start) && r1.contains(&r2.end) {
        Some(r1)
    } else if r2.contains(&r1.start) && r2.contains(&r1.end) {
        Some(r2)
    } else if r1.contains(&r2.start) {
        let end = if r1.end > r2.end { r1.end } else { r2.end };
        Some(r1.start..end)
    } else if r1.contains(&r2.end) {
        let start = if r1.start < r2.start {
            r1.start
        } else {
            r2.start
        };
        Some(Range {
            start: start,
            end: r1.end,
        })
    } else if r2.contains(&r1.start) {
        let end = if r2.end > r1.end { r2.end } else { r1.end };
        Some(Range {
            start: r2.start,
            end: end,
        })
    } else if r2.contains(&r1.end) {
        let start = if r1.start < r2.start {
            r1.start
        } else {
            r2.start
        };
        Some(Range {
            start: start,
            end: r2.end,
        })
    } else {
        None
    }
}

fn wumbo(ranges: Vec<Range<u64>>) -> Vec<Range<u64>> {
    let mut new_ranges = vec![];
    let mut combo_wombo = ranges[0].clone();

    for i in 1..ranges.len() {
        if let Some(r) = merge_or_none(combo_wombo.clone(), ranges[i].clone()) {
            combo_wombo = r;
        } else {
            new_ranges.push(combo_wombo);
            combo_wombo = ranges[i].clone();
        }
    }
    new_ranges.push(combo_wombo.clone());

    if new_ranges.len() == ranges.len() {
        new_ranges
    } else {
        wumbo(new_ranges)
    }
}

fn part_two(mut input: Vec<Range<u64>>) -> u64 {
    input.sort_by(|a, b| b.start.cmp(&a.start));

    let mut count = 0;
    for range in wumbo(input) {
        count += range.end - range.start
    }
    count
}

fn main() {
    // let input_1 = split_lines_with("./input.txt");
    // println!("{:?}", part_one(input_1));
    let input_2 = split_lines_with("./input.txt");
    println!("{:?}", part_two(input_2.0));
}
