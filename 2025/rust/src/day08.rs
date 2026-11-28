use core::fmt;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs;
use std::path::Path;
use std::str::FromStr;

#[derive(PartialEq, Eq, Hash, Debug, Copy, Clone)]
struct Node {
    x: i64,
    y: i64,
    z: i64,
}

#[derive(Debug, Hash, PartialEq, Eq)]
struct ParseNodeError;

impl FromStr for Node {
    type Err = ParseNodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let values = s.split(',').collect::<Vec<&str>>();

        let x_fromstr = values[0].parse::<i64>().map_err(|_| ParseNodeError)?;
        let y_fromstr = values[1].parse::<i64>().map_err(|_| ParseNodeError)?;
        let z_fromstr = values[2].parse::<i64>().map_err(|_| ParseNodeError)?;

        Ok(Node {
            x: x_fromstr,
            y: y_fromstr,
            z: z_fromstr,
        })
    }
}

impl Node {
    fn distance_to(&self, node: Node) -> i64 {
        let total: i64 =
            (node.x - self.x).pow(2) + (node.y - self.y).pow(2) + (node.z - self.z).pow(2);
        total.isqrt()
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Use `self.number` to refer to each positional data point.
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

#[derive(Eq, Hash, Debug, Copy, Clone)]
struct Edge {
    a: Node,
    b: Node,
    distance: i64,
}

impl Edge {
    fn connected_to(&self, other: &Self) -> bool {
        (self.a == other.a || self.a == other.b) || (self.b == other.a || self.b == other.b)
    }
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

#[derive(PartialEq, Eq, Debug, Clone)]
struct Graph {
    first_node: Option<Node>,
    hm: HashMap<Node, HashSet<Node>>,
    size: usize,
}

impl fmt::Display for Graph {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut lines: Vec<String> = Vec::new();
        for entry in self.hm.iter() {
            let mut neighbor_str: Vec<String> = Vec::new();
            for neighbor in entry.1.iter() {
                neighbor_str.push(format!("{neighbor}"));
            }
            lines.push(format!("{} -> [{}]\n", entry.0, neighbor_str.join(",")));
        }
        write!(f, "{}", lines.join("\n"))
    }
}

impl Graph {
    fn new() -> Self {
        Graph {
            first_node: None,
            hm: HashMap::new(),
            size: 0,
        }
    }

    fn insert(&mut self, edge: Edge) {
        if self.first_node.is_none() {
            self.first_node = Some(edge.a);
        }

        self.hm
            .entry(edge.a)
            .or_insert(HashSet::new())
            .insert(edge.b);
        self.hm
            .entry(edge.b)
            .or_insert(HashSet::new())
            .insert(edge.a);

        self.size = self.hm.keys().count();
    }

    fn is_connected(&self) -> bool {
        if let Some(first) = self.first_node {
            self.component_size(first).len() == self.size
        } else {
            false
        }
    }

    fn component_size(&self, start: Node) -> Vec<Node> {
        let mut stack = VecDeque::new();
        let mut visited: Vec<Node> = vec![];

        stack.push_back(start);

        while let Some(node) = stack.pop_front() {
            if !visited.contains(&node) {
                visited.push(node);
                let neighbors = self.hm.get(&node).unwrap();
                for neighbor in neighbors {
                    stack.push_back(*neighbor);
                }
            }
        }

        visited
    }

    fn with_nodes(nodes: Vec<Node>) -> Self {
        Graph {
            first_node: Some(nodes[0]),
            hm: nodes.iter().map(|n| (*n, HashSet::new())).collect(),
            size: nodes.len(),
        }
    }
}

fn component_size(graph: HashMap<Node, Vec<Node>>, start: Node) -> Vec<Node> {
    let mut stack = VecDeque::new();
    let mut visited: Vec<Node> = vec![];

    stack.push_back(start);

    while let Some(node) = stack.pop_front() {
        if !visited.contains(&node) {
            visited.push(node);
            let neighbors = graph.get(&node).unwrap();
            for neighbor in neighbors {
                stack.push_back(*neighbor);
            }
        }
    }

    visited
}
fn read_lines(filename: impl AsRef<Path>) -> Result<Vec<Node>, ParseNodeError> {
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(Node::from_str)
        .collect()
}

fn part_one(input: Vec<Node>, take: usize) -> usize {
    let size = input.len();
    let mut heap = Vec::new();

    for i in 0..size {
        for j in i + 1..size {
            let distance = input[i].distance_to(input[j]);
            heap.push(Edge {
                a: input[i],
                b: input[j],
                distance,
            });
        }
    }

    let mut graph = HashMap::new();
    for node in input {
        graph.insert(node, 1);
    }

    heap.sort();
    let shortest_edges: Vec<Edge> = heap.into_iter().take(take).collect();

    let mut graph = HashMap::new();

    for edge in shortest_edges.iter() {
        graph.entry(edge.a).or_insert(vec![]).push(edge.b);
        graph.entry(edge.b).or_insert(vec![]).push(edge.a);
    }

    let keys: Vec<Node> = graph.clone().into_keys().collect();
    let mut big_visited: Vec<Node> = vec![];
    let mut sizes: Vec<usize> = Vec::new();

    for node in keys {
        if !big_visited.contains(&node) {
            let mut visited = component_size(graph.clone(), node);
            sizes.push(visited.len());
            big_visited.append(&mut visited);
        }
    }
    sizes.sort();
    sizes.reverse();
    sizes.iter().take(3).product()
}

fn part_two(input: Vec<Node>) -> i64 {
    let size = input.len();
    let mut heap = Vec::new();

    for i in 0..size {
        for j in i + 1..size {
            let distance = input[i].distance_to(input[j]);
            heap.push(Edge {
                a: input[i],
                b: input[j],
                distance,
            });
        }
    }

    heap.sort();

    let mut graph = Graph::with_nodes(input);

    for edge in heap.iter() {
        graph.insert(*edge);
        if graph.is_connected() {
            return edge.a.x * edge.b.x;
        }
    }

    0
}

fn main() {
    let input = read_lines("./input.txt").expect("Parsing error");
    println!("{:?}", part_two(input));
}
