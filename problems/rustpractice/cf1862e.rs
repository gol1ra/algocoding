use std::{io::{self, Read}, collections::BinaryHeap, cmp::Reverse};



fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let mut it = input.split_whitespace();

  let t: usize = it.next().unwrap().parse().unwrap();
  let mut out = String::new();

  for _ in 0..t {
    let n: i64 = it.next().unwrap().parse().unwrap();
    let m: i64 = it.next().unwrap().parse().unwrap();
    let d: i64 = it.next().unwrap().parse().unwrap();
    

    let mut heap : BinaryHeap<Reverse<i64>> = BinaryHeap::new();
    let mut sum = 0_i64;
    let mut ans = 0_i64;
    for i in 0..n {
      let a: i64 = it.next().unwrap().parse().unwrap();
      if a > 0 {
        heap.push(Reverse(a));
        sum += a;
        if heap.len() > m as usize {
          if let Some(Reverse(x)) = heap.pop() {
            sum -= x;
          }
        }
      }
      ans = ans.max(sum - d * (i as i64 + 1));
    }
    out += &format!("{ans}\n", );

  }

  print!("{out}");


}