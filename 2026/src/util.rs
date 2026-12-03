// [[file:../README.org::*Utility Functions][Utility Functions:1]]
use std::fmt::Debug;
use std::fs;
use std::path::Path;
use std::str::FromStr;
// Utility Functions:1 ends here

// [[file:../README.org::*Read by Line][Read by Line:1]]
pub fn split_lines_into<T>(filename: impl AsRef<Path>) -> Vec<T>
where
    T: FromStr,
    <T as FromStr>::Err: Debug,
{
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| line.parse::<T>().unwrap())
        .collect()
}
// Read by Line:1 ends here

// [[file:../README.org::*Read by Line, Split by Regex][Read by Line, Split by Regex:1]]
pub fn split_lines_with_fn<T, F>(filename: impl AsRef<Path>, function: F) -> Vec<T>
where
    <T as FromStr>::Err: Debug,
    F: FnMut(&str) -> T,
    T: FromStr,
{
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(function)
        .collect()
}
// Read by Line, Split by Regex:1 ends here
