use std::{collections::HashMap, io::{self, Read}};




fn solve(v : &mut Vec<i64>) -> Option<Vec<i64>> {

  let mut ret: Vec<i64> = Vec::new();
  
  let mut h: HashMap<i64,i8> = HashMap::new();
  let mut visits: HashMap<i64,i8> = HashMap::new();
  let mut sum: i64 = 0;
  let mut count = 0;
  for i in v{
    sum += *i;
    let r = i.abs();
    let c = i.signum() as i8;
    h.entry(r).and_modify(|e| *e += c).or_insert(c);
    if h[&r] != 1 && h[&r] != 0 {
      return None;
    }

    if c == -1 {
      visits.entry(r).and_modify(|f| *f += 1).or_insert(1);
      if visits[&r] > 1 {
        return None;
      }
    }

    count += 1;

    if sum == 0 {
      visits.clear();
      ret.push(count);
      count = 0;
    }

    
  }
  return if sum == 0 {Some(ret)} else {None}
}

fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let mut it = input.split_whitespace();

  let n = it.next().unwrap().parse().unwrap();
  let mut v : Vec<i64> = Vec::new();
  for _ in 0..n {
    v.push(it.next().unwrap().parse().unwrap())
  }

  let r = solve(&mut v);
  
  if r.is_none() {
    print!("-1")
  } else {

    let nk = r.unwrap();
    let joined: String = nk.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ");
    print!("{}\n{}\n", nk.len(), joined);
  }

  
}