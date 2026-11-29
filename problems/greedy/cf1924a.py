import sys




def main(s,n,k):
  curr = set()
  lastletters = []
  
  
  for i in s:
    curr.add(i)
    
    if len(list(curr)) == k:
      lastletters.append(i)
      curr = set()
      
  if len(lastletters) >= n: return "YES"
  else:
    missing = next(chr(ord('a') + j) for j in range(k)
                   if chr(ord('a') + j) not in curr)
    cand = ''.join(lastletters) + missing
    cand += 'a' * (n - len(cand))
    return "NO\n" + cand



if __name__ == "__main__":
  t = int(sys.stdin.readline().rstrip())
  out = []
  for _ in range(t):
    [n,k,_] = [int(i) for i in sys.stdin.readline().rstrip().split()]
    s = sys.stdin.readline().rstrip()
   
    out.append(main(s,n,k))
    
  sys.stdout.write("\n".join(map(str, out)) + "\n")