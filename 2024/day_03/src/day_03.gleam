import gleam/int
import gleam/io
import gleam/list
import gleam/option
import gleam/regexp
import gleam/result
import gleam/string
import simplifile.{read}

fn read_file(filepath: String) -> String {
  let assert Ok(contents) = read(from: filepath)
  contents
  |> string.trim
}

fn part_one(input: String) -> Int {
  let assert Ok(re) = regexp.from_string("mul\\((\\d+),(\\d+)\\)")
  regexp.scan(with: re, content: input)
  |> list.map(fn(x) {
    x.submatches
    |> list.map(fn(e) {
      let assert option.Some(num) = e
      int.parse(num)
      |> result.unwrap(1)
    })
    |> list.fold(1, int.multiply)
  })
  |> list.fold(0, int.add)
}

type Operator {
  Do
  Dont
  Multiply(Int, Int)
}

fn to_operator(m: regexp.Match) -> Operator {
  case m.content {
    "mul" <> _ -> {
      let assert [option.Some(x), option.Some(y)] = m.submatches
      Multiply(
        x |> int.parse |> result.unwrap(1),
        y |> int.parse |> result.unwrap(1),
      )
    }
    "don't" <> _ -> Dont
    "do" <> _ -> Do
    _ -> panic
  }
}

fn handle_mult(x: Int, y: Int, op: Operator) -> Int {
  case op {
    Do -> x * y
    _ -> 0
  }
}

fn compute(lst: List(Operator), op: Operator, acc: Int) -> Int {
  case lst {
    [] | [Do] | [Dont] -> acc
    [o, ..rest] if o == Do || o == Dont -> compute(rest, o, acc)
    [Multiply(x, y), ..rest] -> {
      compute(rest, op, acc + handle_mult(x, y, op))
    }
    _ -> panic
  }
}

fn part_two(input: String) -> Int {
  let assert Ok(re) =
    regexp.from_string("mul\\((\\d+),(\\d+)\\)|don\\'t\\(\\)|do\\(\\)")
  regexp.scan(with: re, content: input)
  |> list.map(to_operator)
  |> compute(Do, 0)
}

pub fn main() {
  io.debug(part_one(read_file("./input.txt")))
  io.debug(part_two(read_file("./input.txt")))
}
