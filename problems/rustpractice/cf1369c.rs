use std::io::{self, Read};


fn main() {
  let mut inp = String::new();
  let mut out = String::new();
  io::stdin().read_to_string(&mut inp).unwrap();
  let mut it = inp.split_whitespace();

  for _ in 0..it.next().unwrap().parse().unwrap() {
    let n = it.next().unwrap().parse().unwrap();
    let k: i64 = it.next().unwrap().parse().unwrap();
    let mut v: Vec<i64> = (0..n).map(|_| it.next().unwrap().parse().unwrap()).collect();
    let mut w: Vec<i64> = (0..k).map(|_| it.next().unwrap().parse().unwrap()).collect();
    v.sort();
    w.sort();
    v.reverse();
    
    let mut sum : i64= (0..k).map(|j| {if w[j as usize] == 1 {2 *v[j as usize]} else {v[j as usize]}}).sum();

    let mut i = k as usize;
    for weight in w {
      if weight > 1 {
        i += (weight - 1) as usize;
        sum += v[i - 1];
      }
    }

    out.push_str(&format!("{sum}\n"));

  }
  print!("{out}")
}