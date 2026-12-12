import math
import unittest

from examples.detection import error, threshold


def midpoint(f, low, high, steps=4096):
    h = (high-low)/steps
    return h*sum(f(low+(k+0.5)*h) for k in range(steps))


class DecisionTests(unittest.TestCase):
    def test_weighted_density_integrals(self):
        for sigma in [.5, 1., 2.]:
            for a in [.25, .75, 1.5, 3.]:
                for p in [.03, .1, .25, .5, .8, .97]:
                    normal = lambda x, m: math.exp(-.5*((x-m)/sigma)**2)/(sigma*math.sqrt(2*math.pi))
                    lo, hi = -a-10*sigma, a+10*sigma
                    for use_map in (True, False):
                        t = min(hi, max(lo, threshold(a,sigma,p,use_map)))
                        reference = p*midpoint(lambda x:normal(x,a),lo,t)
                        reference += (1-p)*midpoint(lambda x:normal(x,-a),t,hi)
                        self.assertAlmostEqual(error(a,sigma,p,use_map), reference, delta=2e-6)
                    self.assertLessEqual(error(a,sigma,p), error(a,sigma,p,False)+1e-14)
    def test_fixed_example_and_validation(self):
        self.assertAlmostEqual(error(1,1,.5), .158655253931457, places=13)
        self.assertAlmostEqual(threshold(1,1,.1), math.log(3), places=13)
        with self.assertRaises(ValueError):
            error(1,0,.5)
        with self.assertRaises(ValueError):
            error(1,1,1.)
