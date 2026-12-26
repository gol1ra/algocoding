use std::io::{self, Read};

fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let mut it = input.split_whitespace();

  let t: usize = it.next().unwrap().parse().unwrap();
  let mut out = String::new();

  for _ in 0..t {
    let mut is_r = false;
    for _ in 0..8 {
      if it.next().unwrap() == "RRRRRRRR" { is_r = true; } 
    }
    out.push(if is_r { 'R' } else { 'B' });
    out.push('\n');
  }

  print!("{out}");
}