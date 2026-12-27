use std::io::{self, Read};


fn main() {
  let mut inp = String::new();
  io::stdin().read_to_string(&mut inp).unwrap();
  let mut it = inp.split_whitespace();

  
  let n = it.next().unwrap().parse().unwrap();
  let mut k: u64 = it.next().unwrap().parse().unwrap();

  if k > n {
    println!("NO");
    return;
  }
  
  let mut v : Vec<u64> = vec![1;k as usize];
  let mut p : usize = 0;

  while k < n {
    if p >= v.len() {
      println!("NO");
      return
    }
    if k + v[p] <= n {
      k += v[p];
      v[p] *=2;
    } else {
      p+=1;
    }
  }
  println!("YES");
  println!("{}", v.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(" "));
  
}