"""Binary antipodal decisions in Gaussian noise (equal error costs)."""
from math import erfc, isfinite, log, log1p, sqrt


def threshold(a: float, sigma: float, plus_prior: float, map_rule: bool = True) -> float:
    """Choose +a iff the received sample is at or above this threshold."""
    if not all(map(isfinite, (a, sigma, plus_prior))) or not (
        1e-6 <= a <= 1e6 and 1e-6 <= sigma <= 1e6 and 0 < plus_prior < 1
    ):
        raise ValueError("use positive amplitude and sigma in [1e-6, 1e6], strict priors")
    return sigma**2 / (2*a) * (log1p(-plus_prior) - log(plus_prior)) if map_rule else 0.0


def error(a: float, sigma: float, plus_prior: float, map_rule: bool = True) -> float:
    t = threshold(a, sigma, plus_prior, map_rule)
    q = lambda z: erfc(z / sqrt(2)) / 2
    return plus_prior * q((a-t)/sigma) + (1-plus_prior)*q((a+t)/sigma)


if __name__ == "__main__":
    print("p_plus  MAP threshold  MAP error  ML error")
    for p in [.10, .25, .50, .75, .90]:
        print(f"{p:.2f} {threshold(1,1,p):14.5f} {error(1,1,p):10.5f} {error(1,1,p,False):9.5f}")
