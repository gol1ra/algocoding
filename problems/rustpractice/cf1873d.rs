use std::io::{self, Read};


fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();

  let mut it = input.split_whitespace().into_iter();

  let mut out = String::new();

  for _ in 1..=it.next().unwrap().parse().unwrap(){
    let n : u32 = it.next().unwrap().parse().unwrap();
    let k : u32= it.next().unwrap().parse().unwrap();
    let s = it.next().unwrap().as_bytes();
    let mut count : u32 = 0;
    let mut p: usize = 0;
    while p < n as usize{
      if s[p] == b'B' {
        count += 1;
        p +=(k-1) as usize;
      }
      p += 1;
    }
    out += &format!("{count}\n")
  }
  print!("{out}");
}