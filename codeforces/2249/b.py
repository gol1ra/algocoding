import sys

from math import floor, ceil

def main(x,k):
  
  mi = floor(k*1.5)
  
  ma = ceil(k*2.5)
  
  if x>= mi and x<= ma:
    return "YES"
  return "NO"

if __name__ == "__main__":
  t = sys.stdin.readline().rstrip()
  out = []
  for _ in range(int(t)):
    [x,k] = [int(i) for i in sys.stdin.readline().rstrip().split()]
    out.append(main(x, k))
      
  sys.stdout.write("\n".join(map(str, out)) + "\n")
    