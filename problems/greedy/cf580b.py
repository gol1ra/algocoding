import sys



def main(v, d):
  
  
  
  if len(v) == 0:
    return 0
  if len(v) == 1:
    return v[0][1]
  
  l = 0 #l inclusive r exclusive
  r = 1
  s = v[l][1]
  m = s
  while r != len(v):
    if v[r][0] < v[l][0] + d:
      s += v[r][1]
      r+=1
    else:
      if s > m: m = s
      s -= v[l][1]
      l+=1
      
  return max(m,s)
      
    

if __name__ == "__main__":
  
  [n,d] = [int(i) for i in sys.stdin.readline().rstrip().split()]
  
  v = []
  for _ in range(n):
    v.append([int(i) for i in sys.stdin.readline().rstrip().split()])
  
  
  # print('-------------------')1
  sys.stdout.write(str(main(sorted(v), d)) + "\n")
    