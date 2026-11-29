import sys

def main(v):
  idxs = []
  for i in range(len(v)):
    if v[i] == 1:
      idxs.append(i)
  
  
  if len(idxs) == 0:
    return 0
  m = len(idxs)//2
  med = idxs[m]
  
  
  cost = 0
  for i, ind in enumerate(idxs):
    cost += abs(med - ind)-abs(i-m)
  
  return cost

if __name__ == "__main__":
  t = sys.stdin.readline().rstrip()
  out = []
  for _ in range(int(t)):
    sys.stdin.readline()
    v = [0]
    for c in sys.stdin.readline():
      v.append(1 if c =='*' else 0)
    v.append(0)
    out.append(main(v))
  
  
  sys.stdout.write("\n".join(map(str, out)) + "\n")
    