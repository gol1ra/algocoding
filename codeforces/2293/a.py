import sys

def main(s):
  count = 0
  currpool = ''
  for c in range(len(s)-1):
    if s[c] == s[c+1]:
      if s[c] != currpool:
        count += 1
        currpool = s[c]
    
    else:
      currpool = ''
      
      
  return count

if __name__ == "__main__":
  t = sys.stdin.readline().rstrip()
  out = []
  for _ in range(int(t)):
    sys.stdin.readline()
    s = sys.stdin.readline().rstrip()
    out.append(main(s))
  sys.stdout.write("\n".join(map(str, out)) + "\n")
