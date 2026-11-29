import sys




def main(v):
  
  
  currsize = 0
  groupcount = 0
  p = 0
  while p < len(v):
    minsize = v[p]
    currsize += 1
    if currsize >= minsize:
      groupcount += 1
      currsize = 0
    p += 1
    
  return groupcount
  
  

if __name__ == "__main__":
  t = int(sys.stdin.readline().rstrip())
  out = []
  for _ in range(t):
    sys.stdin.readline()
    v = [int(i) for i in sys.stdin.readline().rstrip().split()]
        
    out.append(main(sorted(v)))
    
  sys.stdout.write("\n".join(map(str, out)) + "\n")