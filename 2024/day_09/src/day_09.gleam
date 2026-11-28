import gleam/int
import gleam/io
import gleam/list
import gleam/string
import simplifile.{read}

pub type FileBlock {
  Block(id: Int, files: Int, free_space: Int)
}

fn read_file(filepath: String) -> List(FileBlock) {
  let assert Ok(contents) = read(from: filepath)
  let chunks =
    contents
    |> string.trim
    |> string.to_graphemes
    |> list.sized_chunk(2)
    |> list.map(int.parse)
  chunks
  |> list.zip(list.range(0, list.length(chunks)))
  |> list.map(fn(e) {
    let [files, free_space] = case e.0 {
      [a, b] -> [a, b]
      [a] -> [a, 0]
      _ -> [0, 0]
    }
    Block(id: e.1, files, free_space)
  })

  [Block(1, 1, 1)]
}

pub fn main() {
  io.debug(read_file("./example.txt"))
}
