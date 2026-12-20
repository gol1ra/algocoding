use std::{collections::HashMap, io::{self, Read}};

fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  
  let mut it = input.split_whitespace().into_iter();

  let mut out = String::new();

  for _ in 1..=it.next().unwrap().parse().unwrap(){
    it.next();
    let s = it.next().unwrap();

    let mut d : HashMap<char, u32> = HashMap::new();


    for i in s.chars() {
      d.entry(i).and_modify(|e| {*e += 1}).or_insert(1);
    }

    let mut total_unique: u32 = d.keys().count() as u32;
    let mut m: u32 = 0;
    
    let mut d_new : HashMap<char, bool> = HashMap::new();
    let mut new: u32 = 0;
    for i in s.chars() {
      if !d_new.contains_key(&i) {
        new += 1;
        d_new.insert(i, true);
      }
      d.entry(i).and_modify(|e| {*e -=1});
      if d[&i] <= 0 {
        total_unique -= 1
      }
      if new+total_unique > m {
        m = new + total_unique;
      }
    }

    out += &format!("{m}\n");
  }

  
  print!("{out}");
}