import sys

def main(v):
  seen = set()
  i = j = 0
  count = 0
  while j < len(v):
    if v[j] not in seen:
      seen.add(v[j])
      j += 1
    else:
      count += 1
      if i > 0 and v[i-1] == v[j]:
        count += 1
      while v[j] in seen:
        seen.remove(v[i])
        i += 1
  return count



if __name__ == "__main__":
  t = sys.stdin.readline().rstrip()
  out = []
  for _ in range(int(t)):
    sys.stdin.readline()
    v = [int(i) for i in sys.stdin.readline().rstrip().split()]
    r = main(v)
    out.append(r)
  sys.stdout.write("\n".join(map(str, out)) + "\n")
