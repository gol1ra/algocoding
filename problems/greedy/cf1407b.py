import sys
from math import gcd


def main(v):
    n = len(v)
    used = [False] * n
    g = 0
    res = []
    for _ in range(n):
        best = -1
        for j in range(n):
            if not used[j] and gcd(g, v[j]) > (gcd(g, v[best]) if best != -1 else -1):
                best = j
        used[best] = True
        g = gcd(g, v[best])
        res.append(v[best])
    return res
  
  
if __name__ == "__main__":
  t = int(sys.stdin.readline().rstrip())
  out = []
  for _ in range(t):
    sys.stdin.readline()
    v = [int(i) for i in sys.stdin.readline().rstrip().split()]
        
    out.append(" ".join(map(str, main(v))))
    
  sys.stdout.write("\n".join(map(str, out)) + "\n")