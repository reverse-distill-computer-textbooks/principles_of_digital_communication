# Start here

An independent companion to Robert G. Gallager’s *Principles of Digital Communication*, Cambridge University Press, 2008, print ISBN 978-0-521-87907-1. The guide follows the [official Cambridge print contents](https://assets.cambridge.org/97805218/79071/toc/9780521879071_toc.pdf) and is distinct from Gallager's 1968 information-theory text. The examples and questions are original. Examples that involve a waveform or a link use theoretical models or offline samples, not a real transmission.

## Keep three design questions separate

- **What does the source require?** Lossless coding removes redundancy without changing the messages. Quantization deliberately discards detail. Its result depends on the source distribution and on how errors are penalized.
- **What can the channel preserve?** Choose a signal representation, then ask whether bandwidth, noise, or time variation invalidates its assumptions. Orthogonality in a mathematical basis does not guarantee orthogonality after a physical channel.
- **What decision should the receiver make?** The likelihood describes the observations under a hypothesis. For minimum average error, the prior and decision costs also matter. A symbol error rate under one source mix does not establish performance under another.

## Quantizer lab

![Weighted histogram, three scalar quantizer cells, and their centroids](images/quantizer.svg)

A sensor sees mostly small values but occasionally a high reading. Chapter 3's problem is not to preserve every value, but to choose a few reconstructions that minimize squared error under a specified source distribution. With increasing real-valued reconstructions, squared-distance nearest-neighbor cells are contiguous; for a fixed cell the best reconstruction is its weighted centroid. The dynamic program fits exactly k nonempty cells by minimizing over the last cell's left edge. For a range of weight W, weighted sum S, and weighted square sum T, its cost is (WT−S²)/W. Integer prefix moments compute these statistics without subtracting nearly equal floating-point moment estimates; the summed rational objective is compared in floating point.

For the six-point demo, increasing from two to three cells cuts mean-square error from about 2.952 to 0.477. That comparison fits and scores the same histogram; it does not establish generalization, entropy-constrained coding performance, or optimality for vector quantization. Both ports compare 1,215 small histogram/cell-count cases against exhaustive partitions, check the returned partition's cost, and verify nearest-neighbor distortion. The Python partition oracle uses exact rational arithmetic.

[Python quantizer](examples/quantizer.py) · [Rust quantizer](examples/quantizer.rs) · [Python independent partition checks](tests/test_quantizer.py)

## Detection lab

In a scalar teaching channel, transmit either −a or +a and add independent zero-mean Gaussian noise with standard deviation σ. For equal error costs and +a prior p, MAP selects +a at observations above σ² log((1−p)/p)/(2a); ML instead uses zero. When a and σ are both 1 and p is 0.10, the MAP threshold is about 1.09861; predicted errors are about 7.006% under MAP versus 15.866% under ML. MAP improves *average* decision error for the assumed prior, not the conditional error for both classes. Indeed it accepts more misses for the rarer +a to reduce false positives.

Both ports compare 144 policy/parameter cases with independent integration of the normal densities. Python computes the tail using the standard-library complementary error function; Rust uses an absolute-error approximation, not a high-relative-accuracy extreme-tail calculator. The lab is an analytic decision example, not hardware validation.

[Python detector](examples/detection.py) · [Rust detector](examples/detection.rs) · [Python density-integration checks](tests/test_detection.py)

## Edition notes

The nine chapters include the within-chapter appendices and exercise sections at the positions listed by Cambridge. Practice questions in this companion are independent and do not reproduce exercises or solutions. The reference list and subject index are in the print edition. A separate chapter index and full-text search are included here.
