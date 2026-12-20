use std::io::{self, Read};

fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let mut it = input.split_whitespace();

  let w: usize = it.next().unwrap().parse().unwrap();

  let mut out: String = String::new();

  if w > 2 && w%2==0 {
    out = String::from("YES");
  } else {
    out = String::from("NO");
  }

  print!("{out}");
}