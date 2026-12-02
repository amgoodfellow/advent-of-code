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

## Day 1: Dusty Shed

### Part 1

``` rust
pub fn part_one(filename: impl AsRef<Path>) -> usize {
    let input = util::split_lines_into::<usize>(filename);
    let mut counts: HashMap<usize, usize> = HashMap::with_capacity(input.len());

    for e in input {
        counts.entry(e).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut tuple_list = counts.into_iter().collect::<Vec<(usize, usize)>>();
    tuple_list.sort_by(|a, b| b.1.cmp(&a.1));
    tuple_list.into_iter().take(3).map(|(a, _)| a).product()
}
```

### Part 2

``` rust
pub fn part_two(filename: impl AsRef<Path>) -> usize {
    let input = util::split_lines_into::<usize>(filename);
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for e in input {
        counts.entry(e).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut tuple_list = counts.into_iter().collect::<Vec<(usize, usize)>>();
    tuple_list.sort_by(|a, b| a.1.cmp(&b.1));
    tuple_list.into_iter().take(3).map(|(a, _)| a).product()
}
```

### Notes

Nothing too crazy so far. I'm happy to have a very generic
`split_lines_into<T>` function. I think this shall be very useful for at
least a few more days this year

I feel like there's probably a cleaner way to handle the collecting of
the hashmap into a sorted vector of tuples. If I were to go back and
improve this in some way, it would be that.
