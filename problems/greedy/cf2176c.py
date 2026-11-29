import sys

def solve():
    input = sys.stdin.readline
    t = int(input())
    out = []
    for _ in range(t):
        n = int(input())
        a = list(map(int, input().split()))
        odds = sorted([x for x in a if x & 1], reverse=True)
        evens = sorted([x for x in a if not (x & 1)], reverse=True)
        O, E = len(odds), len(evens)

        if O == 0:
            out.append(' '.join(['0'] * n))
            continue

        o1 = odds[0]
        B = (O - 1) // 2
        PE = [0] * (E + 1)
        for i in range(E):
            PE[i + 1] = PE[i] + evens[i]

        res = []
        for k in range(1, n + 1):
            if k - 1 <= E:
                res.append(o1 + PE[k - 1])
            elif k - 1 <= E + 2 * B:
                if E == 0:
                    res.append(o1 if (k - 1) % 2 == 0 else 0)
                else:
                    if (k - 1 - E) % 2 == 0:
                        res.append(o1 + PE[E])
                    else:
                        res.append(o1 + PE[E - 1])
            else:
                res.append(0)
        out.append(' '.join(map(str, res)))

    sys.stdout.write('\n'.join(out))

if __name__ == "__main__":
    solve()