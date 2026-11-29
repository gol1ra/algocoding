import sys




def main(o,e):
  if len(o) == 0: return max(e)
  if len(e) == 0: return max(o)
  
  return sum(e) + sum(o) - len(o) + 1



if __name__ == "__main__":
  t = int(sys.stdin.readline().rstrip())
  out = []
  for _ in range(t):
    sys.stdin.readline()
    v = [int(i) for i in sys.stdin.readline().rstrip().split()]
    
    o = []
    e = []
    for i in v:
      if i%2 == 0:
        e.append(i)
      else:
        o.append(i)
        
    out.append(main(o,e))
    
  sys.stdout.write("\n".join(map(str, out)) + "\n")