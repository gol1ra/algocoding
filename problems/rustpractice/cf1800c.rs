use std::collections::BinaryHeap;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let t: usize = it.next().unwrap().parse().unwrap();
    let mut out = String::new();

    for _ in 0..t {
        let n: usize = it.next().unwrap().parse().unwrap();
        let mut heap: BinaryHeap<i64> = BinaryHeap::new();
        let mut ans: i64 = 0;

        for _ in 0..n {
            let x: i64 = it.next().unwrap().parse().unwrap();
            if x > 0 {
                heap.push(x);
            } else if let Some(top) = heap.pop() {
                ans += top;
            }
        }

        out.push_str(&format!("{ans}\n"));
    }

    print!("{out}");
}