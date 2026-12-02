mod day01;
mod util;

fn main() {
    println!("{}", day01::part_one("./puzzle.txt"));
    println!("{}", day01::part_two("./puzzle.txt"));
}

#[test]
fn part_one_test() {
    let result = day01::part_one("./sample.txt");
    let expected = 186276;
    assert_eq!(expected, result);
}

#[test]
fn part_two_test() {
    let result = day01::part_two("./sample.txt");
    let expected = 193050;
    assert_eq!(expected, result);
}
