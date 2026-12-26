use std::io::{self, Read};


fn main() {
  let mut inp = String::new();
  io::stdin().read_to_string(&mut inp).unwrap();
  let mut it = inp.split_whitespace();

  
  let n = it.next().unwrap().parse().unwrap();
  
  let v: Vec<i64> = (0..n).map(|_| {let t : i64 = it.next().unwrap().parse().unwrap(); if t < 0 {1} else {0}}).collect() ;
  let mut pref: Vec<i64> = vec![0;n+1];
  pref[0] = 0;
  for i in 1..(n+1) {
    pref[i as usize] = pref[(i-1) as usize] + v[i-1 as usize]
  }
  let mut o = 0_i64;
  let mut e = 0_i64;

  for i in pref {
    if i%2 != 0 {
      o+=1;
    } else {
      e+=1;
    }
  }
 
  let ans : i64 = (o*(o-1) + e*(e-1))/2;
  print!("{} {}\n", n*(n+1)/2 - ans as usize, ans);
  
}