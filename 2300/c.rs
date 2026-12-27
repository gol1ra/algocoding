use std::io::{self, Read};

const B: usize = 450;

fn main() {
  let mut input = String::new();
  io::stdin().read_to_string(&mut input).unwrap();
  let mut it = input.split_whitespace();
  let t: usize = it.next().unwrap().parse().unwrap();
  let mut out = String::new();

  for _ in 0..t {
    let n: usize = it.next().unwrap().parse().unwrap();
    let q: usize = it.next().unwrap().parse().unwrap();
    let mut a: Vec<i64> = (0..n).map(|_| it.next().unwrap().parse().unwrap()).collect();
    let nb = (n + B - 1) / B;

    let build = |a: &[i64], b: usize| -> (i64, i64) {
      let l = b * B;
      let r = (l + B).min(a.len());
      (l..r).map(|i| a[i]).fold((i64::MAX, i64::MIN), |(mn, mx), v| (mn.min(v), mx.max(v)))
    };

    let (mut bmn, mut bmx): (Vec<i64>, Vec<i64>) = (0..nb).map(|b| build(&a, b)).unzip();

    for _ in 0..q {
      let typ: u8 = it.next().unwrap().parse().unwrap();
      if typ == 1 {
        let p: usize = it.next().unwrap().parse::<usize>().unwrap() - 1;
        let v: i64 = it.next().unwrap().parse().unwrap();
        a[p] = v;
        let (mn, mx) = build(&a, p / B);
        bmn[p / B] = mn;
        bmx[p / B] = mx;
      } else {
        let x: i64 = it.next().unwrap().parse().unwrap();
        let mut ans: i64 = -1;

        for b in 0..nb {
          let l = b * B;
          let r = (l + B).min(n);
          if l > 0 && a[l-1].min(a[l]) <= x && x <= a[l-1].max(a[l]) {
            ans = (l - 1) as i64;
            break;
          }
          if bmn[b] <= x && x <= bmx[b] {
            for i in l..r-1 {
              if a[i].min(a[i+1]) <= x && x <= a[i].max(a[i+1]) {
                ans = i as i64;
                break;
              }
            }
            if ans != -1 { break; }
          }
        }

        out.push_str(&format!("{}\n", if ans == -1 { -1 } else { ans + 1 }));
      }
    }
  }
  print!("{out}");
}