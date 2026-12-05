import sys

def main(s):
  
  m = s[0]
  for i in range(1, len(s)):
    if s[i] != m:
      return i
    
  return len(s)

if __name__ == "__main__":
  t = sys.stdin.readline().rstrip()
  out = []
  for _ in range(int(t)):
    n = int(sys.stdin.readline())
    s = sys.stdin.readline().rstrip()
    out.append(main(s))
      
  sys.stdout.write("\n".join(map(str, out)) + "\n")
    