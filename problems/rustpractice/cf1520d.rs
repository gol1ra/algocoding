use std::io::{self, Read};
use std::collections::HashMap;




fn main() {
  let mut inp = String::new();
  let mut out = String::new();
  io::stdin().read_to_string(&mut inp).unwrap();
  let mut it = inp.split_whitespace();


  for _ in 0..it.next().unwrap().parse().unwrap() {

    let n = it.next().unwrap().parse().unwrap();
    let mut h: HashMap<i64, i64> = HashMap::new();
    for j in (0..n).map(|k: i64| {let m : i64= it.next().unwrap().parse().unwrap(); m-k}) {
      *h.entry(j).or_insert(0) += 1;
    }

    let ans: i64 = h.values().map(|&v| v * (v - 1) / 2).sum();
    out.push_str(&format!("{ans}\n"));
  } 
  print!("{out}")
}