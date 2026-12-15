import sys

def main(n,k):
  
  # 1, 3, 6, 12, 24, ... min seqeunce
  # 0, 1, 2, 3, 4, ... pow of 2 (min)
  
  
  if k-1 > n:
    return None
  
  else:
    return [2**(n-k+1)] + [3 << (n - k +1+ i) for i in range(k-1)]
  

if __name__ == "__main__":
  t = sys.stdin.readline().rstrip()
  out = []
  for _ in range(int(t)):
    
    n,k = map(int, sys.stdin.readline().rstrip().split())
    r = main(n,k)
    out.append("NO" if r == None else "\n".join([ "YES",str(k)," ".join(map(str, r))]))
  sys.stdout.write("\n".join(map(str, out)) + "\n")
