use std::io::{self, Read};

fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let mut it = input.split_whitespace();

  let t: usize = it.next().unwrap().parse().unwrap();
  let mut out = String::new();

  for _ in 0..t {
    let _n: usize = it.next().unwrap().parse().unwrap();
    let s = it.next().unwrap().as_bytes();

    let mut ans = 0i64;
    for ch in s.chunk_by(|a, b| a == b) {
      if ch[0] == b'B' {
        ans += ch.len() as i64;
      } else {
        ans += (ch.len() / 2) as i64;
      }
    }
    out.push_str(&format!("{ans}\n"));
  }
    print!("{out}");
}