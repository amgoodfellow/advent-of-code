import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/string
import simplifile.{read}

fn read_lines(filepath: String) -> List(String) {
  let assert Ok(contents) = read(from: filepath)
  contents
  |> string.trim
  |> string.split(on: "\n")
}

pub type Direction {
  Ascending
  Descending
  Static
}

fn read_lines_as_int(filepath: String) -> List(List(Int)) {
  let assert Ok(contents) = read(from: filepath)
  contents
  |> string.trim
  |> string.split(on: "\n")
  |> list.map(fn(line) {
    string.split(line, on: " ")
    |> list.map(fn(x) { int.parse(x) |> result.unwrap(0) })
  })
}

fn get_direction(element: List(Int)) -> Direction {
  case element {
    [a, b] if a < b -> Ascending
    [a, b] if a > b -> Descending
    _ -> Static
  }
}

fn is_safe(levels: List(Int)) -> Bool {
  let windows = list.window(levels, by: 2)
  let assert Ok(first_element) = list.first(windows)
  let initial_direction = get_direction(first_element)

  list.all(windows, fn(e) {
    let assert [a, b] = e
    let difference = a - b |> int.absolute_value
    let current_direction = get_direction(e)
    difference >= 1
    && difference <= 3
    && current_direction == initial_direction
    && current_direction != Static
  })
}

fn safe_pair(a: Int, b: Int, d: Direction) -> Bool {
  let difference = a - b |> int.absolute_value
  let current_direction = get_direction([a, b])
  difference >= 1 && difference <= 3 && current_direction == d
}

fn is_safe_rec(
  lst: List(Int),
  d: Direction,
  used_buffer: Bool,
  acc: List(Int),
) -> #(Bool, List(Int)) {
  io.debug(lst)
  case lst {
    [_] | [] -> panic
    [current, next] -> #(safe_pair(current, next, d) || !used_buffer, acc)
    [current, next, ..rest] -> {
      case safe_pair(current, next, d) {
        False if used_buffer -> #(False, acc)
        False if !used_buffer ->
          is_safe_rec([next, ..rest], d, True, list.append(acc, [next]))
        _ ->
          is_safe_rec([next, ..rest], d, used_buffer, list.append(acc, [next]))
      }
    }
  }
}

// fn part_one(file_path: String) -> Int {
//   read_lines_as_int(file_path)
//   |> list.map(fn(x) {
//     let assert [first, second, ..] = x
//     is_safe_rec(x, get_direction([first, second]), True, [])
//   })
//   |> list.count(fn(a) { a })
// }

fn part_two(file_path: String) -> Int {
  read_lines_as_int(file_path)
  |> list.map(fn(x) {
    let assert Ok(last) = list.last(x)
    let assert [first, second, ..] = x
    let direction = case get_direction([first, last]) {
      Static -> get_direction([first, second])
      other -> other
    }
    let answer = is_safe_rec(x, direction, False, [])
    io.debug(answer)
    answer.0 && is_safe_rec(answer.1, direction, True, []).0
  })
  |> list.count(fn(a) { a })
}

pub fn main() {
  io.debug(part_two("./input.txt"))
}
