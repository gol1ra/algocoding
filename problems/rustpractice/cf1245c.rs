use std::io::{self, Read};



const MOD: i64 = 1_000_000_007;



fn solve(inp : &[u8]) -> i64 {
  let mut prev  = b' ';
  let mut c1 = 1i64;
  let mut c2 = 1i64;

  let mut ans = 1i64;

  for i in 0..inp.len()-1 {
    if inp[i] == b'm' || inp[i] == b'w' {
      return 0;
    }


    if prev == inp[i] && (inp[i] == b'u' || inp[i] == b'n') {
      let t = (c1 + c2 ) % MOD;
      c1 = c2;
      c2 = t;
    } else {

      ans = (c2*ans) % MOD;
      c1 = 1;
      c2 = 1;

    }
    prev = inp[i];
    
  }

  (c2*ans) % MOD

}

fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let inp = input.as_bytes();
  
  println!("{}", solve(inp))
}