import sys




factorial = [1] * 300001
for i in range(1, 300001):
  factorial[i] = factorial[i-1] * i % 998244353

def main(v):
  
  n = len(v)
  
  
  d = {}
  
  for i in v:
    
    d[i] = d.get(i, 0 ) + 1
      
  return (n * factorial[n] - factorial[n-1] * sum(c*(c-1) for c in d.values())) % 998244353
      
  


if __name__ == "__main__":
  t = sys.stdin.readline().rstrip()
  out = []
  for _ in range(int(t)):
    sys.stdin.readline()
    v = [int(i) for i in sys.stdin.readline().rstrip().split()]
    r = main(v)
    out.append(r)
  sys.stdout.write("\n".join(map(str, out)) + "\n")
