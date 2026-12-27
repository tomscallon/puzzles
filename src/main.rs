#[macro_use]
mod macros;
mod nurikabe;

fn main() {
    let puzzle = nurikabe::Puzzle::new(
        5,
        5,
        hash_map! {
          (1, 1) => 3,
        },
    );

    println!("{}", puzzle)
}
