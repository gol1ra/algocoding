use std::io::{self, Read};



fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let mut it = input.split_whitespace();


  let n = it.next().unwrap().parse().unwrap();
  let mut sum = 0;
  let mut mi : i64 = i64::MIN;
  for _ in 1..=n {
    let a: i64 = it.next().unwrap().parse().unwrap();
    let b : i64= it.next().unwrap().parse().unwrap();
    sum += b-a;
    if sum > mi {mi = sum}
  }
  print!("{}\n", mi);

}