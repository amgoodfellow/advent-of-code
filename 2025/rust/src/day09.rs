use std::cmp::{Ordering, Reverse};
use std::fmt;
use std::fs;
use std::path::Path;
use std::str::FromStr;

#[derive(PartialEq, Eq, Hash, Debug, Copy, Clone)]
struct Node {
    x: i64,
    y: i64,
}

#[derive(Debug, Hash, PartialEq, Eq)]
struct ParseNodeError;

impl FromStr for Node {
    type Err = ParseNodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let values = s.split(',').collect::<Vec<&str>>();

        let x_fromstr = values[0].parse::<i64>().map_err(|_| ParseNodeError)?;
        let y_fromstr = values[1].parse::<i64>().map_err(|_| ParseNodeError)?;

        Ok(Node {
            x: x_fromstr,
            y: y_fromstr,
        })
    }
}

impl Node {
    fn distance_to(&self, node: Node) -> i64 {
        let total: i64 = (node.x - self.x).pow(2) + (node.y - self.y).pow(2);
        total.isqrt()
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Use `self.number` to refer to each positional data point.
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Eq, Hash, Debug, Copy, Clone)]
struct Edge {
    a: Node,
    b: Node,
    distance: i64,
}

impl fmt::Display for Edge {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Use `self.number` to refer to each positional data point.
        write!(f, "[{} -- {}, d={}]", self.a, self.b, self.distance)
    }
}

impl Ord for Edge {
    fn cmp(&self, other: &Self) -> Ordering {
        self.distance.cmp(&other.distance)
        //other.distance.cmp(&self.distance)
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        self.a == other.a && self.b == other.b && self.distance == other.distance
    }
}

fn read_lines(filename: impl AsRef<Path>) -> Result<Vec<Node>, ParseNodeError> {
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(Node::from_str)
        .collect()
}
//let mut matrix = vec![vec!['.'; max_x]; max_y];

fn part_one(input: Vec<Node>) -> u64 {
    let size = input.len();
    let mut list = vec![];

    for i in 0..size {
        for j in i + 1..size {
            let distance =
                (input[i].x.abs_diff(input[j].x) + 1) * (input[i].y.abs_diff(input[j].y) + 1);
            list.push(distance);
        }
    }

    list.into_iter().max().unwrap_or(0)
}

fn part_two(input: Vec<Node>) -> u64 {
    let size = input.len();
    let mut list = vec![];
    let mut columns = vec![];
    let mut rows = vec![];

    for i in 0..size {
        for j in i + 1..size {
            if input[i].x == input[j].x {
                columns.push((input[i], input[j]));
            } else if input[i].y == input[j].y {
                rows.push((input[i], input[j]));
            }
        }
    }

    println!("{:?}", columns);
    println!("{:?}", rows);

    list.into_iter().max().unwrap_or(0)
}

fn main() {
    let input = read_lines("./sample.txt").unwrap();
    println!("{:?}", part_two(input));
}
