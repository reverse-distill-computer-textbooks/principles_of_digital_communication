"""Fit a mean-square optimal scalar quantizer to a small weighted histogram."""
from dataclasses import dataclass
from math import inf


@dataclass(frozen=True)
class Quantizer:
    spans: tuple[tuple[int, int], ...]  # half-open histogram-index ranges
    levels: tuple[float, ...]
    mse: float


def fit(values: list[int], weights: list[int], bins: int) -> Quantizer:
    """Fit exactly bins nonempty contiguous cells with free centroids.

    Dynamic programming minimizes weighted SSE in O(bins*n*n) time. Integer
    prefix moments avoid cancellation; comparing rational costs uses f64.
    """
    n = len(values)
    if not 1 <= bins <= n <= 256 or len(weights) != n:
        raise ValueError("need 1 <= bins <= histogram size <= 256")
    if any(type(x) is not int or abs(x)>1000 for x in values) or any(
            a >= b for a,b in zip(values,values[1:])):
        raise ValueError("values must be distinct ascending integers in ±1000")
    if any(type(w) is not int or not 1 <= w <= 1000 for w in weights):
        raise ValueError("weights must be integers in 1..1000")
    mass, first, second = [0], [0], [0]
    for x,w in zip(values,weights):
        mass.append(mass[-1]+w)
        first.append(first[-1]+w*x)
        second.append(second[-1]+w*x*x)

    def stats(i,j):
        w, s, q = mass[j]-mass[i], first[j]-first[i], second[j]-second[i]
        return s/w, (w*q-s*s)/w

    row = [0.0] + [inf]*n
    pivots = [[0]*(n+1) for _ in range(bins+1)]
    for k in range(1,bins+1):
        nxt = [inf]*(n+1)
        for end in range(k,n+1):
            for start in range(k-1,end):
                d = row[start] + stats(start,end)[1]
                if d < nxt[end]:
                    nxt[end], pivots[k][end] = d, start
        row = nxt
    end = n
    out = []
    for k in range(bins,0,-1):
        start = pivots[k][end]
        out.append((start,end))
        end = start
    spans = tuple(reversed(out))
    return Quantizer(spans,tuple(stats(i,j)[0] for i,j in spans),row[n]/mass[n])


if __name__ == "__main__":
    for k in [1,2,3]:
        q = fit([-6,-5,-1,0,1,8],[1,1,5,8,5,2],k)
        levels = ", ".join(f"{x:.6f}" for x in q.levels)
        print(f"{k} bins: levels [{levels}]; mse {q.mse:.6f}")
