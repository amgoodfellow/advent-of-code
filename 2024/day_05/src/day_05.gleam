import gleam/dict
import gleam/int
import gleam/io
import gleam/list
import gleam/order
import gleam/result
import gleam/string
import simplifile.{read}

fn read_file(filepath: String) -> #(List(#(Int, Int)), List(List(Int))) {
  let assert Ok(contents) = read(from: filepath)
  let assert #(rules_list, [_, ..unparsed_manuals]) =
    contents
    |> string.trim
    |> string.split("\n")
    |> list.split_while(fn(a) { a != "" })

  let rules =
    rules_list
    |> list.map(fn(e) {
      let assert [x, y] = string.split(e, "|")
      let assert Ok(x) = x |> int.parse
      let assert Ok(y) = y |> int.parse
      #(x, y)
    })
  //    |> list.sort(by: fn(a, b) { int.compare(a.0, b.0) })

  let manuals =
    unparsed_manuals
    |> list.map(fn(x) {
      string.split(x, ",")
      |> list.map(int.parse)
      |> list.map(result.unwrap(_, 0))
    })

  #(rules, manuals)
}

fn get_middle(lst) -> Int {
  list.index_fold(lst, 0, fn(acc, e, i) {
    acc
    + case i == list.length(lst) / 2 {
      True -> e
      False -> 0
    }
  })
}

fn part_one(filepath: String) -> Int {
  let #(rules, manuals) = read_file(filepath)

  let ordering_dict =
    rules
    |> list.fold(dict.new(), fn(acc, rule) {
      acc
      |> dict.insert(#(rule.0, rule.1), order.Lt)
      |> dict.insert(#(rule.1, rule.0), order.Gt)
    })

  manuals
  |> list.map(fn(manual) {
    let sorted_manual =
      list.sort(manual, fn(a, b) {
        ordering_dict |> dict.get(#(a, b)) |> result.unwrap(order.Eq)
      })

    case sorted_manual == manual {
      True -> get_middle(manual)
      False -> 0
    }
  })
  |> int.sum
}

fn part_two(filepath: String) -> Int {
  let #(rules, manuals) = read_file(filepath)

  let ordering_dict =
    rules
    |> list.fold(dict.new(), fn(acc, rule) {
      acc
      |> dict.insert(#(rule.0, rule.1), order.Lt)
      |> dict.insert(#(rule.1, rule.0), order.Gt)
    })

  manuals
  |> list.map(fn(manual) {
    let sorted_manual =
      list.sort(manual, fn(a, b) {
        ordering_dict |> dict.get(#(a, b)) |> result.unwrap(order.Eq)
      })

    case sorted_manual == manual {
      True -> 0
      False -> get_middle(sorted_manual)
    }
  })
  |> int.sum
}

pub fn main() {
  part_one("./input.txt") |> io.debug
  part_two("./input.txt") |> io.debug
}
