// [[file:../README.org::*Read by Line][Read by Line:1]]
use std::fmt::Debug;
use std::fs;
use std::path::Path;
use std::str::FromStr;
// Read by Line:1 ends here

// [[file:../README.org::*Read by Line][Read by Line:2]]
pub fn split_lines_into<T: FromStr>(filename: impl AsRef<Path>) -> Vec<T>
where
    <T as FromStr>::Err: Debug,
{
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| line.parse::<T>().unwrap())
        .collect()
}
// Read by Line:2 ends here
