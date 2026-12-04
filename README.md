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

## Day 3: Foggy Forest

### Part 1

``` rust
pub fn part_one(filename: impl AsRef<Path>) -> usize {
    let input: Vec<Vec<char>> = util::split_lines_with_fn(filename, |line| line.chars().collect());

    let mut sum = 0;
    for x in 0..input.len() {
        for y in 0..input[0].len() {
            if input[x][y] == '#' {
                // check for squares assuming current is top left
                let smallest_side_length = min(input.len() - x, input[0].len() - y);
                if smallest_side_length > 0 {
                    for n in 1..smallest_side_length {
                        let top_right = input[x + n][y];
                        let bottom_left = input[x][y + n];
                        let bottom_right = input[x + n][y + n];
                        match (top_right, bottom_left, bottom_right) {
                            ('#', '#', '#') => sum += 1,
                            _ => (),
                        }
                    }
                }
            }
        }
    }
    sum
}
```

### Part 2

``` rust
pub fn part_two(filename: impl AsRef<Path>) -> usize {
    let input: Vec<Vec<char>> = util::split_lines_with_fn(filename, |line| line.chars().collect());

    let mut sum = 0;
    for x in 0..input.len() {
        for y in 0..input[0].len() {
            if input[x][y] == '#' {

                // check for squares assuming current is top left
                // increment y, then go down all of x, keeping track of delta_x, delta_y
                // use the same offsets to compute other relative positions
                for j in y + 1..input[x].len() {
                    for i in x..input.len() {
                        if input[i][j] == '#' {
                            let delta_x = j - y;
                            let delta_y = i - x;
                            if j < delta_y || y < delta_y {
                                continue;
                            }
                            let bottom_right =
                                input.get(i + delta_x).and_then(|v| v.get(j - delta_y));
                            let bottom_left =
                                input.get(x + delta_x).and_then(|v| v.get(y - delta_y));
                            match (bottom_left, bottom_right) {
                                (Some('#'), Some('#')) => sum += 1,
                                _ => (),
                            }
                        }
                    }
                }
            }
        }
    }
    sum
}
```

### Notes

- Part 2 took me an embarassingly long time to realize how to compute
  the rotated square's new coordinate
- I also wish I could get rid of the overflow checks for `delta_x`,
  `delta_y` and either wrap it into the iteration or into the Option
  chain going on when checking the input array
