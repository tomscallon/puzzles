mod nurikabe;

fn main() {
  let puzzle = nurikabe::Puzzle::new(
    5,
    5,
    vec![nurikabe::Position::new(1, 1)],
  );
  println!("{:?}", puzzle)
}
