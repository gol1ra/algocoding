use std::io::{self, Read};

fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let mut it = input.split_whitespace();

  let t: usize = it.next().unwrap().parse().unwrap();
  let mut out = String::new();

  for _ in 0..t {
    let n: u64 = it.next().unwrap().parse().unwrap();
    let m: u64 = it.next().unwrap().parse().unwrap();
    let l1: u64 = it.next().unwrap().parse().unwrap();
    let _r1: u64 = it.next().unwrap().parse().unwrap();
    let l2: u64 = it.next().unwrap().parse().unwrap();
    let _r2: u64 = it.next().unwrap().parse().unwrap();

    let flag = if l1 < l2 {
        n >= l1 + 1
      } else if l1 > l2 {
        false
      } else {
        n > m + l1
    };

    out.push_str(if flag { "Fish\n" } else { "Cat\n" });
  }
  print!("{out}");
}