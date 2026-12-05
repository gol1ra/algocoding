import sys

def main(n, v):
  bins = []

  for i in v:
    s = str(bin(i))[2::]
    s = '0'*(8-len(s)) + s
    bins.append(s)

  s1 = [None]*8
  s0 = [None]*8

  for j in range(8):
    z = set()
    o = set()
    for ind, i in enumerate(bins):
      if i[j] == '1':
        o.add(ind)
      else:
        z.add(ind)
    s1[j] = o
    s0[j] = z

  t = 0
  for i in v:
    t = t| i

  best = n

  for q in range(7):
    if ((t >> q) & 1) == 0:
      continue

    j = 7 - q
    c = s1[j]

    cur = 0
    for ind in c:
      cur = cur | v[ind]

    need = (t & ~((1 << (q + 1)) - 1)) & ~cur

    if need == 0:
      extra = 0
    else:
      impos = 10**9
      dp = [impos] * 128
      dp[0] = 0

      for ind in s0[j]:
        em = v[ind] & need
        if em == 0:
          continue

        for mask in range(127, -1, -1):
          if dp[mask] != impos and dp[mask] + 1 < dp[mask | em]:
            dp[mask | em] = dp[mask] + 1

      extra = dp[need]
      if extra == impos:
        continue

    if len(c) + extra < best:
      best = len(c) + extra

  return n - best


if __name__ == "__main__":
  t = int(sys.stdin.readline().rstrip())
  out = []

  for _ in range(t):
    n = int(sys.stdin.readline().rstrip())
    v = [int(i) for i in sys.stdin.readline().rstrip().split()]
    out.append(main(n, v))

  sys.stdout.write("\n".join(map(str, out)) + "\n")