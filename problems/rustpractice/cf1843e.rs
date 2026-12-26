use std::io::{self, Read};

fn check(v: &[i64], segs: &[(usize, usize)], pref: &mut [i64]) -> bool {
    let n = v.len();
    pref[0] = 0;
    for i in 0..n {
        pref[i + 1] = pref[i] + v[i];
    }
    for &(l, r) in segs {
        let ones = pref[r] - pref[l - 1];   // 1-indexed [l, r] → pref[r] - pref[l-1]
        let len = (r - l + 1) as i64;
        if 2 * ones > len {
            return true;
        }
    }
    false
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let t: usize = it.next().unwrap().parse().unwrap();
    let mut out = String::new();

    for _ in 0..t {
        let n: usize = it.next().unwrap().parse().unwrap();
        let m: usize = it.next().unwrap().parse().unwrap();

        let mut segs: Vec<(usize, usize)> = Vec::with_capacity(m);
        for _ in 0..m {
            let l: usize = it.next().unwrap().parse().unwrap();
            let r: usize = it.next().unwrap().parse().unwrap();
            segs.push((l, r));
        }

        let q: usize = it.next().unwrap().parse().unwrap();
        let changes: Vec<usize> = (0..q).map(|_| it.next().unwrap().parse().unwrap()).collect();

        let mut v = vec![0i64; n];
        let mut pref = vec![0i64; n + 1];

        // apply first k changes (k is 1-indexed count)
        let apply = |v: &mut Vec<i64>, k: usize| {
            for x in v.iter_mut() { *x = 0; }
            for &pos in &changes[..k] {
                v[pos - 1] = 1;
            }
        };

        // if all q changes don't suffice, answer is -1
        apply(&mut v, q);
        if !check(&v, &segs, &mut pref) {
            out.push_str("-1\n");
            continue;
        }

        // binary search smallest k in [1, q] such that apply(k) passes
        let mut lo = 1usize;
        let mut hi = q;
        while lo < hi {
            let mid = (lo + hi) / 2;
            apply(&mut v, mid);
            if check(&v, &segs, &mut pref) {
                hi = mid;          // mid works → answer ≤ mid
            } else {
                lo = mid + 1;      // mid fails → answer > mid
            }
        }
        out.push_str(&format!("{lo}\n"));
    }

    print!("{out}");
}