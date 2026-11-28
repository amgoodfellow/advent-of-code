use std::{path::Path, str::FromStr};

#[derive(Debug, PartialEq)]
enum TerminalOutput {
    Cd(String),
    Ls,
    Dir { name: String, size: usize },
    File { name: String, size: usize },
}

impl FromStr for TerminalOutput {
    type Err = ();

    fn from_str(input: &str) -> Result<TerminalOutput, Self::Err> {
        let a = &input[0..3];
        match a {
            "$ c" => Ok(TerminalOutput::Cd("ah".to_string())),
            "$ l" => Ok(TerminalOutput::Ls),
            "dir" => Ok(TerminalOutput::Dir {
                name: input[4..input.len()].to_string(),
                size: 0,
            }),
            _ => {
                let split_line = input.split_ascii_whitespace().collect::<Vec<&str>>();

                Ok(TerminalOutput::File {
                    name: split_line[1].to_string(),
                    size: split_line[0].parse::<usize>().unwrap(),
                })
            }
        }
    }
}

fn line_from(filename: impl AsRef<Path>) -> Vec<TerminalOutput> {
    std::fs::read_to_string(filename)
        .unwrap()
        .lines()
        .filter_map(|line| TerminalOutput::from_str(line).ok())
        .collect()
}

fn part_one(input: &[TerminalOutput]) -> Option<usize> {
    for line in input {}
    println!("{:?}", input);
    None
}

fn main() {
    println!("{:?}", part_one(&line_from("../input/sample")));
}
