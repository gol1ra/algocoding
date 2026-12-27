use std::io::{self, Read};

const MOD: i64 = 998244353;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let t: usize = it.next().unwrap().parse().unwrap();
    let mut out = String::new();

    for _ in 0..t {
        let n: usize = it.next().unwrap().parse().unwrap();
        let m: i64 = it.next().unwrap().parse().unwrap();

        let mut ans: i64 = 1;

        for i in 1..=n {
            let b: i64 = it.next().unwrap().parse().unwrap();

            // For the i-th element of the final sorted sequence,
            // it can have 0..=min(i-1, m-b) smaller elements to its right.
            let choices = (i as i64).min(m - b + 1);

            ans = ans * (choices % MOD) % MOD;
        }

        out.push_str(&format!("{ans}\n"));
    }

    print!("{out}");
}