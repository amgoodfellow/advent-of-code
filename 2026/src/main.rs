mod day02;
mod util;

fn main() {
    let input = std::fs::read_to_string("puzzle.txt").unwrap();
    println!("{}", day02::part_one(input.trim()));
    println!("{}", day02::part_two(input.trim()));
}
