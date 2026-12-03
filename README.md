---
title: Advent of Code
---

# Layout

At the root of this project directory, there are separate folders for
each year.

Inside each year, there are folders for each day following the format
`day-xx`

Inside of each day will be a folder for the language the day's puzzle
was completed in, as well as a folder for puzzle inputs. Often the
language will be Rust, but there might be extra ones if I was feeling
very motivated. I think AoC is fun for seeing how different languages
nudge you in different directions. Each Rust solution will be a full
cargo project, just because I think it's more convenient than breaking
things into workspaces.

Also! A new change starting in `2022/` will be the addition of a [Nix
Flake](https://nixos.wiki/wiki/Flakes)

# Latest Solved Problem:

## Day 2: Fulminating Farmland

### Part 1

``` rust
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
```

### Part 2

``` rust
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
```

### Notes

- I decided to change how the input works for this puzzle, since the
  puzzle text itself is just relatively small string, and the waypoint
  options are a repeating cycle. So instead of getting a filename, these
  days get a simple `&str` just gotten from `std::fs::read_to_string`
  and `trim`
- Part 2 is very cute - I like that it can all be solved with a very
  simple sort. The ease of part 2 with the custom sorting does make me
  wonder if there's a more clever approach for calculating distances. If
  I had more time, I'd be tempted to try and think of something better
  there
