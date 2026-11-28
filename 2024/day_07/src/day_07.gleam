import gleam/int
import gleam/io
import gleam/list
import gleam/string
import simplifile.{read}

fn list_string_to_int(lst: List(String)) -> List(Int) {
  lst
  |> list.map(int.parse)
  |> list.map(fn(e) {
    let assert Ok(e) = e
    e
  })
}

fn read_file(filepath: String) -> List(#(Int, List(Int))) {
  let assert Ok(contents) = read(from: filepath)
  contents
  |> string.trim
  |> string.split(on: "\n")
  |> list.map(fn(e) {
    let assert [total, rest] = string.split(e, on: ":")
    let assert Ok(total) = int.parse(total)
    let numbers =
      rest |> string.trim |> string.split(on: " ") |> list_string_to_int

    #(total, numbers)
  })
}

fn concat_ints(a: Int, b: Int) -> Int {
  let combined = int.to_string(a) <> int.to_string(b)
  let assert Ok(result) = combined |> int.parse
  result
}

fn is_valid(acc: Int, goal: Int, lst: List(Int)) -> Bool {
  case list.is_empty(lst) {
    True -> acc == goal
    False if acc <= goal -> {
      let assert [first, ..rest] = lst
      is_valid(acc + first, goal, rest)
      || is_valid(acc * first, goal, rest)
      || is_valid(concat_ints(acc, first), goal, rest)
    }
    _ -> False
  }
}

fn solve(filepath: String) -> Int {
  let input = read_file(filepath)

  input
  |> list.fold(from: 0, with: fn(acc, e) {
    let #(goal, lst) = e
    case is_valid(0, goal, lst) {
      True -> acc + goal
      False -> acc
    }
  })
}

pub fn main() {
  solve("./input.txt")
  |> io.debug
}
