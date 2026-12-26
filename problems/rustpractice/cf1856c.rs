use std::io::{self, Read};



fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let t: usize = it.next().unwrap().parse().unwrap();
    let mut out = String::new();

    for _ in 0..t {
        
        let n: usize = it.next().unwrap().parse().unwrap();
        let k: usize = it.next().unwrap().parse().unwrap();
        let v: Vec<usize> = (0..n).map(|_| it.next().unwrap().parse().unwrap()).filter(|e| *e<=n).rev().collect();
        let diff : Vec<i64>= (0..n-1).map(|i| v[i] as i64 - v[i+1]as i64).collect();
        for i in 0..v.len()-1 {
            let c = k;
            if 
        }
    }

    print!("{out}");
}