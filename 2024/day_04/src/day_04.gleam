import gleam/int
import gleam/io
import gleam/list
import gleam/option
import gleam/result
import gleam/string
import simplifile.{read}

fn read_file(filepath: String) -> List(List(String)) {
  let assert Ok(contents) = read(from: filepath)
  contents
  |> string.split("\n")
  |> list.map(fn(line) { string.to_graphemes(line) })
}

fn count_horizontal(lst: List(String)) -> Int {
  lst
  |> list.window(by: 4)
  |> list.count(where: fn(l) {
    case l {
      ["X", "M", "A", "S"] -> True
      ["S", "A", "M", "X"] -> True
      _ -> False
    }
  })
}

fn part_one(puzzle: List(List(String))) -> Int {
  puzzle
  |> list.map(count_horizontal)
  |> io.debug

  puzzle
  |> list.transpose
  |> list.map(count_horizontal)
  |> io.debug
  1
}

pub fn main() {
  part_one(read_file("./example.txt"))
}
