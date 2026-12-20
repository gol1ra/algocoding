use std::{collections::HashMap, io::{self, Read}};
use std::collections::BTreeMap;




fn solve(arr : &Vec<i64>) -> i64{
  

  let mut h: BTreeMap<i64, i64> = BTreeMap::new();
  for i in arr {
    h.entry(*i).and_modify(|e| *e += 1).or_insert(1);
  }
  let mut prev = 0;
  let mut prevkey: &i64 = &0;
  let mut count = prev;
  for i in h.keys() {
    if *i == *prevkey + 1 {
      if h[i] > prev {count += h[i] - prev}
      prev = h[i];
    } else {
      count += h[i];
      prev = h[i];
    }
    prevkey = i;
  }
  count
}


fn main() {
  let mut input = String::new();
  let mut out = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let mut it = input.split_whitespace();

  for _ in 1..=it.next().unwrap().parse().unwrap() {
    let n: usize = it.next().unwrap().parse().unwrap();
    let mut v:Vec<i64> = Vec::new();
    for _ in 0..n {
      v.push(it.next().unwrap().parse().unwrap());
    }
    let r: i64 = solve(&v);
    out += &format!("{r}\n");
  }
  print!("{out}");
}