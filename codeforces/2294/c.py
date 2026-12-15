import sys

from math import floor, ceil

import sys

def main(n, v):
  
  p = [0] * (n + 1)
  for i in range(n):
    p[i + 1] = p[i] + v[i]
  s = p[n]

  pos = [None] * n
  for i in range(1, n - 1):
    if p[i] == -1:
      pos[i] = 'any' if s == -1 else None
    else:
      num = p[i] * (s + 1)
      den = 1 + p[i]
      pos[i] = num // den if num % den == 0 else None

  r = 0
  d = {}
  for j in range(1, n):
    if j >= 2 and pos[j - 1] is not None:
      d[pos[j - 1]] = d.get(pos[j - 1], 0) + 1
    r += d.get(p[j], 0) + d.get('any', 0)
  return r


if __name__ == "__main__":
  t = sys.stdin.readline().rstrip()
  out = []
  for _ in range(int(t)):
    n = int(sys.stdin.readline())
    v = [int(i) for i in sys.stdin.readline().rstrip().split()]
    out.append(main(n, v))
      
  sys.stdout.write("\n".join(map(str, out)) + "\n")
    