# 3. Quantizing numerical sources

Quantization is a controlled many-to-one mapping: the decoder recovers a representative, not the original real value. Use the [paired quantizer lab](../start.md#quantizer-lab) to make the distortion and design assumptions observable.

## 3.1 Specify distortion before specifying resolution

Start with a source distribution, a reproduction alphabet, and a loss. Squared error penalizes large deviations, is analytically tractable, and need not match an application's tolerance for outliers. A reported mean squared error (MSE) should identify the source, scaling, clipping convention, and whether the average is empirical or analytic. If amplitude doubles, numerical MSE quadruples for the same relative fidelity.

## 3.2 Build a one-sample quantizer from cells and representatives

A scalar quantizer assigns each real x to a cell and reconstructs at a cell's representative r. Squared distortion is E[(X−r(X))²]. For fixed B-bit labels there are at most 2ᴮ representatives; the bit choice and the geometry are different. A uniform partition is cheap to implement, but nonuniform cells can trade resolution in sparse regions for lower weighted error where the source is concentrated.

### 3.2.1 Given representatives, find the closest one

Under squared error and a fixed reproduction set, pointwise nearest-neighbor assignment minimizes expected distortion. Sorted r₁<r₂<… give midpoint boundaries. With r₁=−1 and r₂=3, the decision boundary is 1, regardless of source density; an explicit tie rule matters if the source has point mass there. Rate-penalized assignments can shift these boundaries because cells then have different costs.

### 3.2.2 Given the regions, compute conditional centers

For a positive-probability cell S, r*=E[X|X∈S] minimizes squared error by the identity E[(X−r)²|S]=Var(X|S)+(r−E[X|S])². For an empty cell, the current objective cannot identify a representative. Treat it explicitly: preserve it, reseed it in a populated area, or reduce level count. Median rather than mean would suit absolute error.

### 3.2.3 Alternate assignment and reconstruction

Lloyd–Max alternates midpoint reassignment and conditional-centroid updates. Each substep does not increase distortion in exact arithmetic for the fixed objective, but the joint problem is nonconvex. Train with multiple initializations, report the achieved distortion and empty cells, and assess on separate samples when training data is finite. For equally likely samples 0,1,4,5 initialized at 0 and 4, the boundary splits the pairs; one centroid update gives 0.5 and 4.5, reducing MSE from 0.5 to 0.25. This example stabilizes after the update, not a general global proof.

## 3.3 Allocate a codebook in several dimensions

Vector quantization groups d samples and assigns them jointly to codewords in ℝᵈ. With K fixed labels the payload budget is log₂K bits per vector when K is a power of two; squared Euclidean error sums across d coordinates, so compare per dimension when d changes. Joint coding can exploit correlations and pack cells efficiently. For a pair that nearly lies on a diagonal, representatives on that diagonal may beat a Cartesian grid with the same total K. Search, codebook storage, training coverage, and vector delay all grow in importance.

## 3.4 Entropy coding changes the optimization target

Cell probabilities are generally unequal. Compress a sequence of cell indices losslessly to approach its discrete entropy H(J) bits/symbol, and keep distortion determined by the quantizer. A two-cell quantizer with probabilities (0.9,0.1) needs one bit for a one-index prefix code but has H(J)≈0.469 bits per index; blocking or a suitable stream coder can approach that rate. Joint design can minimize D+λR for a chosen rate weight λ: the distortion cost (x−rᵢ)² and a label cost roughly λ(−log₂pᵢ) then both influence assignment.

## 3.5 The high-resolution approximation and its requirements

At high resolution the source density is nearly constant over occupied cells and overload is small. For a uniform scalar cell of width Δ, the conditional MSE about its midpoint is approximately Δ²/12. Halving Δ adds approximately one entropy bit per sample and quarters granular MSE. The model breaks down near sharp spikes, point masses, large cells, or substantial clipping. Report overload distortion separately when using a fixed aperture.

## 3.6 Differential entropy is not the bit count of an analog sample

For a density f, h(X)=−∫f(x)log₂f(x)dx when defined. Under scaling Y=aX, h(Y)=h(X)+log₂|a| for nonzero a; h can therefore be negative or depend on units. The number approximating a quantized index entropy is h(X)−log₂Δ, where the unit dependence cancels. For uniform X on [0,0.25] measured in volts, h=−2 in that scale. With 16 equal bins the width is 1/64 and h−log₂Δ=4 bits, exactly the discrete entropy.

## 3.7 Connect scalar step size, entropy, and error

Small uniform cells have pⱼ≈f(xⱼ)Δ, giving H(J)≈h(X)+log₂(1/Δ). Combining this with D≈Δ²/12 gives D≈2²⁽ʰ⁻ᴴ⁾/12. This relation is about entropy-coded rate, not a guarantee that a bounded 8-bit device with arbitrary source will reach it. For uniform [0,1] with 64 equal cells, the probabilities and midpoint integrals make H=6 and D=1/(12×64²)≈2.03×10⁻⁵ exactly.

## 3.8 Compare cell shapes at the same rate in two dimensions

For near-uniform density in small 2D cells, local MSE per coordinate is the cell's normalized second moment times cell area. Square area V has per-coordinate MSE V/12. The regular hexagon achieves G=5/(36√3)≈0.08019 rather than 1/12≈0.08333; the ratio is about 0.962, a modest 0.17 dB shaping advantage at equal area. Match area (or rate), not diameter, and account for edge cells and nearest-neighbor complexity before changing geometry.

## 3.9 What to retain from the distortion analysis

There are three decisions: a distortion function that reflects the task, feasible cell geometry and reconstructions, and a coding scheme for indices. A smaller MSE is not proof of a lower output rate; the index probabilities can change. Conversely, entropy coding can reduce bit rate without changing one representative. Distribution drift can damage both rate and distortion, so track both against the same evaluation population.

## 3.10 Extensions to nonuniform resolution

High-resolution derivations describe continuous allocation approximations. A realized design still requires integer codebook size, cells that cover the supported range, and measured tails. Distinguish fixed-rate geometry (effectively a count constraint) from entropy-coded geometry (an average log-volume constraint).

### 3.10.1 Allocate scalar cells following a density law

Let ν(x) be the local number of cells per unit x, so Δ(x)≈1/ν(x). For fixed K, the smooth approximation to distortion is ∫f(x)ν(x)⁻²dx/12 with ∫ν(x)dx=K. Lagrange optimization gives ν(x)∝f(x)¹⁄³; a region with eight times the density gets twice as many levels per unit x. At fixed entropy approximation instead, for the same local shape the average logarithmic width is constrained, and Jensen's inequality favors uniform widths for squared error. Both conclusions presuppose a reliable high-rate regime and suitable tail treatment.

### 3.10.2 Allocate variable-area cells in the plane

With similarly shaped 2D cells, local squared error per coordinate grows proportionally to cell area, so an ideal fixed-size codebook density solves min ∫f(x)/ν(x)dx with ∫ν(x)dx=K. This gives ν(x)∝√f(x), or twice the local point density when f quadruples. Boundary transitions generally cannot maintain identical cell shape everywhere. At fixed entropy and common shape, the corresponding log-area constraint makes constant area the high-rate benchmark; test finite designs rather than assuming asymptotic gains.

## 3.11 Original practice checks

**Q.** An 8-bit uniform ADC covers [−2,2] without overload for a uniform input. What MSE does its midpoint reconstruction achieve, and what changes at 9 bits?  
**A.** Width Δ=4/256=1/64 yields 1/(12×64²) in squared input units. Adding a bit halves width and quarters MSE. If the range is too narrow, quantization inside the interval is no longer the whole error.

**Q.** Given values −3, 0 and 5 with cell weights 1,2,1, what representative minimizes squared error?  
**A.** (−3+0+5)/4=0.5. It need not be an observed value. For squared distortion with an integer output requirement, evaluate the adjacent integers and set a tie convention.

**Q.** After a learning run, the scalar codebook used fewer bits after entropy coding, but MSE rose. Is that necessarily a failure?  
**A.** Not if the operating objective is rate at a given tolerable distortion, or weighted D+λR. Report the operating point, evaluate on held-out samples, and state whether the lower rate offsets the added distortion.
