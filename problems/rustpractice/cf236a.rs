use std::{collections::HashMap, io::{self, Read}};

fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  
  let mut dis : HashMap<char,bool>= HashMap::new();

  for i in input.trim().chars() {
    dis.entry(i).or_insert(true);
  }

  let out = if dis.iter().count() %2 == 1 {"IGNORE HIM!"} else {"CHAT WITH HER!"};
  print!("{out}");
}