import sys




def main(val):
  carrysum = 0
  coincount = 0
  p = 0
  
  v = []
  for i in val:
    v.append(-i)
  
  
  while p < len(v):
    if v[p] < 0:
      carrysum -= v[p]  
    else:
      if carrysum >= v[p]:
        carrysum -= v[p]
      
      else:
        coincount += v[p] - carrysum
        carrysum = 0
    p += 1
  return coincount
  

if __name__ == "__main__":
  t = int(sys.stdin.readline().rstrip())
  out = []
  for _ in range(t):
    sys.stdin.readline()
    v = [int(i) for i in sys.stdin.readline().rstrip().split()]
        
    out.append(main(v))
    
  sys.stdout.write("\n".join(map(str, out)) + "\n")