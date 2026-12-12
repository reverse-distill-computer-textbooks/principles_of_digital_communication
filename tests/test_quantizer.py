from itertools import combinations, product
from fractions import Fraction
import unittest
from examples.quantizer import fit


class QuantizerTests(unittest.TestCase):
    def test_exhaustive_partitions(self):
        xs = [-7,-3,0,2,10]
        for ws in product([1,2,5], repeat=len(xs)):
            for k in range(1,len(xs)+1):
                def cost(edges):
                    total = 0
                    for i,j in zip(edges,edges[1:]):
                        mass = sum(ws[i:j])
                        centroid = Fraction(sum(w*x for w,x in zip(ws[i:j],xs[i:j])),mass)
                        total += sum(w*(x-centroid)**2 for w,x in zip(ws[i:j],xs[i:j]))
                    return total/sum(ws)
                target = min(cost((0,*c,len(xs))) for c in combinations(range(1,len(xs)),k-1))
                q = fit(xs,list(ws),k)
                self.assertAlmostEqual(q.mse, float(target), places=11)
                self.assertAlmostEqual(q.mse, float(cost((0,*(j for i,j in q.spans)))))
                self.assertAlmostEqual(q.mse, sum(w*min((x-a)**2 for a in q.levels)
                                                  for x,w in zip(xs,ws))/sum(ws))

    def test_boundaries(self):
        self.assertEqual(fit([-1,1],[1,1],1).mse,1.0)
        self.assertEqual(fit([-1,1],[1,1],2).mse,0.0)
        for args in [([],[],1),([1,1],[1,1],2),([1],[0],1),([1],[1],2)]:
            with self.assertRaises(ValueError):
                fit(*args)
