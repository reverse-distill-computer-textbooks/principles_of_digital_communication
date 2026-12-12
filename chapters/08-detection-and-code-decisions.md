# 8. Decisions, redundancy, and decoding

How should a receiver turn a noisy observation into a discrete decision, and how can the sender make those decisions less error-prone? Keep the observation model, decoder objective, and code constraints separate. Use the [paired detection lab](../start.md#detection-lab) to check how a simulated observation changes the decision.

## 8.1 From received samples to a decision

An entire waveform can contain scores of noisy samples and still encode one bit. First identify the subset of the data that carries information about the hypothesis. For known signals in white Gaussian noise, that means projecting onto the signal set's span. Then choose a decision rule based on the objective. A decoder minimizing average wrong messages is not necessarily the decoder minimizing the cost of missing a particular class.

**Why now?** A signal-space representation from earlier chapters becomes useful only after we specify what to do with its coordinates. The projection reduces the observation; the decision rule uses priors, noise statistics, and loss to choose an output.

## 8.2 Binary likelihood and its thresholds

Let pᵢ(y) be the observation density under Hᵢ, and πᵢ its prior probability. For equal costs of mistakes, choose H₁ when p₁(y)/p₀(y) > π₀/π₁ (with a declared tie rule). This is maximum a posteriori probability (MAP); maximum likelihood (ML) omits the priors and coincides with MAP for equal priors. More generally, if false alarms cost C₁₀ and misses cost C₀₁, with zero cost for correct decisions, the threshold becomes π₀ C₁₀/(π₁ C₀₁).

**Worked example.** Suppose an event is expected once in ten observations, and a particular reading is five times more likely with the event than without it. Posterior odds are 5/9, so MAP still favors absence. A miss costing three times as much as a false alarm reduces the decision threshold to 3, reversing the decision. A posterior probability and an action are different things.

## 8.3 Reducing Gaussian detection to geometry

For white Gaussian noise, the likelihood decreases with squared Euclidean distance to the candidate signal. Distinct candidate waveforms induce distinct Gaussian means, not distinct covariance matrices. This simple rule is appropriate only with that observation model; colored Gaussian noise instead gives a distance weighted by the inverse covariance, or Euclidean distance in whitened coordinates.

### 8.3.1 The sign decision for opposite PAM levels

With transmitted values −A and +A, noise variance σ² and equal priors, the detector compares the sample to zero. The error probability is Q(A/σ), where Q(x) is the probability that a standard normal variable exceeds x. If A = 2 and σ = 1, either conditional error is Q(2) ≈ 0.02275. This equal error property comes from symmetry and not from the word “binary.”

### 8.3.2 Two levels need not be centered at zero

For candidates a < b, the equal-prior threshold is (a+b)/2 and the error is Q((b−a)/(2σ)). With unequal priors the threshold shifts by σ² log(πₐ/πᵦ)/(b−a). With a = 1, b = 5, σ = 1 and equal priors, the threshold is 3, not zero, and the error is still Q(2). Adding a common offset preserves distances but can waste energy if zero is the physical baseline.

### 8.3.3 Real-vector detection by a scalar projection

For means s₀ and s₁ with independent noise coordinates of variance σ², compare (y−(s₀+s₁)/2)·(s₁−s₀) to zero for equal priors. Components orthogonal to s₁−s₀ are shared and contribute no evidence. The normalized separation yields error Q(‖s₁−s₀‖/(2σ)). Example: means (2,1) and (2,−3) differ only in coordinate two; the first coordinate can be ignored, and their midpoint threshold on the second is −1.

### 8.3.4 Complex samples and the real decision axis

In circular complex noise where E|Z|² = N₀, the real and imaginary components each have variance N₀/2. Distances use the complex norm, and differences of distances involve Re{dᴴy} rather than the complex value dᴴy itself. Confusing complex noise power with the variance of either axis produces a factor-of-two error in the argument of Q. A phase rotation applied to both the means and the observation preserves distances in this circular model.

### 8.3.5 Waveforms, templates, and matched projections

For known antipodal signals ±s(t), correlate the received waveform with the unit-energy template s/‖s‖. Under real white noise of two-sided spectral density N₀/2, this leaves signal values ±√E and noise variance N₀/2, with E = ∫|s(t)|²dt. Thus the ideal timing-known error is Q(√(2E/N₀)). A unit-energy template and a unit-amplitude pulse are not synonymous: changing pulse duration at fixed amplitude changes energy.

## 8.4 Multiple candidates and sequences

With m equally likely vectors and spherical Gaussian noise, choose the nearest candidate; boundaries form Voronoi regions. When observations mix symbols across times, the candidate is a complete hypothesis sequence, not just a point in one slot.

### 8.4.1 From pairwise comparisons to decision regions

For equal priors, compare each squared distance. Pairwise confusion with a candidate at distance d requires crossing its bisector and occurs with probability Q(d/(2σ)); the total error is bounded by the sum over competitors, since these crossing events can overlap. For three equally likely orthogonal vectors of equal norm √E, both competitors stand at distance √(2E), giving the same two-term upper bound at each transmitted vector.

### 8.4.2 Consecutive QAM observations without memory

Independent per-symbol noise and a memoryless channel make an uncoded sequence's likelihood a product across times. Square QAM then separates again into real and imaginary decisions: for coordinates in {−3, −1, 1, 3}, the thresholds are −2, 0, and 2 along each axis. A received sample 2.4 − 0.3i maps to 3 − i. This decomposition stops working as soon as the admissible sequences are constrained by a code or as soon as the channel introduces memory.

### 8.4.3 Arbitrary modulation and joint metrics

When adjacent transmit pulses overlap at observation time, symbol-by-symbol slicing can combine mutually inconsistent hypotheses. A finite-pulse-memory model lets a state retain just the past symbols that affect the next output. For r = x₀ + x₁ + z, the single output gives identical means for (+1,−1) and (−1,+1); independent observations at the sequence boundaries can make them distinguishable. Model the entire observation span before assigning a per-symbol decision.

## 8.5 Choosing signal sets to spread alternatives apart

Signal geometry trades distance, dimensionality, and transmission resources. Two equally energetic orthogonal signals are at distance √(2E), while two antipodal signals are at distance 2√E. The orthogonal construction nevertheless scales to many alternatives by allocating additional dimensions. Compare schemes at equal energy per information bit and equal bandwidth or rate before treating the geometric answer as an engineering win.

### 8.5.1 Centering an orthogonal set into a simplex

Start with m equal-length orthogonal vectors and subtract their common centroid. Pairwise distances are unchanged, but centered energy becomes E(1−1/m). With m = 4 and original energy 12, the common shift reduces per-point energy to 9 and the squared distance remains 24. The resulting vectors live in a space of dimension m−1 since they sum to zero.

### 8.5.2 Doubling the choices with both signs

Using ± each unit axis gives 2m points in m dimensions. Opposite points on the same axis are twice the radius apart; points on different axes have distance √2 times the radius. Under equally likely signals and spherical noise, the chosen coordinate is the largest absolute projection and its sign gives the transmitted polarity estimate. This formulation is useful because it distinguishes dimension cost from number of messages.

### 8.5.3 Conditioning on the transmitted coordinate

In the orthogonal case with equal energies and independent noise, condition on the correct coordinate Y, distributed as N(√E,σ²). The other m−1 coordinates are independent N(0,σ²), so P(correct) = E[Φ(Y/σ)ᵐ⁻¹]. This formula avoids assuming that competitor-crossing events are independent unconditionally; all share the same noisy correct coordinate. Compare it to a union bound to see why the bound can become loose when m is large.

## 8.6 Fixed-length coding across several observations

An encoder maps k information bits to one of 2ᵏ permitted length-n words. Rate k/n is the cost in channel uses; minimum Hamming distance d controls guaranteed hard-decision correction up to ⌊(d−1)/2⌋ errors. For a Gaussian observation of modulated codewords, a soft metric can use reliability information that a hard slicer discards.

### 8.6.1 Sign patterns from Hadamard rows

Hadamard sign rows are mutually orthogonal, so two distinct rows differ in half their coordinates. With four rows at length four, two bits can select a row, and row pairs have distance two. Adding negatives yields eight words, with distance two between different axes and distance four within a row/negative pair. Distance two can detect one bit flip, but cannot guarantee correction of even one flip.

### 8.6.2 Boolean polynomials as a family of block codes

A binary Reed–Muller code evaluates low-degree Boolean polynomials on all inputs. For three Boolean variables, the degree-at-most-one family has four coefficients, eight evaluation points, and minimum distance four: distinct affine forms differ by a nonzero affine function, which is either balanced or identically one. This gives a concrete rate-distance tradeoff. Larger degrees increase the available coefficients but can introduce codewords with smaller weight.

## 8.7 What a noisy link can support asymptotically

The coding theorem is an existence statement at large block lengths under a channel model. It separates rates where arbitrarily low error is achievable from rates for which vanishing error is impossible. It does not select the cheapest finite-length decoder.

### 8.7.1 A channel specified by a transition table

A discrete memoryless channel has law W(y|x) and factors over uses for a specified input sequence. Conditioned on the input structure, each output draws only from its own row. Correlated errors on repeated transmissions are evidence to check the memoryless assumption, not a justification to quietly treat a measured average crossover rate as a complete model.

### 8.7.2 Optimizing mutual information over input use

Capacity per use is maxₚ I(X;Y). The input probabilities are part of the optimization; equal signaling is optimal for a binary symmetric channel but need not be for an asymmetric one. A channel flipping each bit independently with probability 0.1 has capacity 1−h₂(0.1) ≈ 0.531 bits/use. Sending a binary symbol in every use does not imply delivery of one reliable information bit/use.

### 8.7.3 Why rates above capacity cannot have vanishing error

A uniformly selected message with rate R and length n has entropy nR bits. The data-processing and memoryless channel bounds give I(message; observations) ≤ nC. Fano's inequality bounds the remaining message uncertainty by 1 + PₑnR. Together they imply R ≤ C + 1/n + PₑR, so vanishing error above C contradicts the chain of inequalities. This simple argument is a weak converse, not a proof that every above-capacity code's error tends to one.

### 8.7.4 Why rates below capacity are achievable

Choose an input distribution with mutual information above the target R. In a random-coding argument, the transmitted codeword and output are jointly typical with high probability as n grows. Each independent wrong candidate has roughly an exponentially small probability of appearing jointly typical, with exponent I(X;Y) minus an arbitrarily small margin. A union bound over roughly 2ⁿᴿ candidates can therefore vanish. The existence argument is not a recommendation to store an exponentially large random codebook.

### 8.7.5 White Gaussian noise with a power constraint

For a real scalar channel y = x+z with additive Gaussian variance σ² and mean-square input constraint P, capacity is ½ log₂(1+P/σ²) bits/use. For one complex channel use with total noise power N₀ and total signal power P, the corresponding expression is log₂(1+P/N₀), with the same power split between two real dimensions. At SNR 3 the scalar value is 1 bit/use; rate in bits/s still requires naming the number of independent dimensions per second.

## 8.8 Redundancy produced by an encoder with memory

A convolutional encoder emits symbols determined by new input bits and its internal state. Its finite-state diagram unfolds into a trellis. This is well matched to streams and bounded memory, but the number of states grows rapidly with memory length; define termination or use another clear convention so the decoder knows which endpoints are allowed.

### 8.8.1 Comparing possible paths through the trellis

For independent observations, a branch metric is the negative log-likelihood contribution for the hypothesized outputs. Add metrics along a path. Hard metrics count disagreements after slicing; soft metrics for Gaussian observations sum squared distances to predicted waveforms. Examples with equally many wrong hard signs can have distinct soft costs, because a value near a threshold should contribute less evidence than a large wrong-sign sample.

### 8.8.2 Keeping one survivor per state

If two paths reach the same state at the same time, the cheaper one can replace the more expensive one for any common continuation. That observation proves the Viterbi recursion, provided prior/transition penalties are included in the metric where relevant and the state captures all dependence. For two predecessor costs 4 and 6 with new branch costs 5 and 1, the second predecessor survives at total 7 rather than 9. A local survivor is optimal only among paths to its state, not necessarily across all end states.

## 8.9 What to diagnose when decoding fails

Check the real decision variable first: whether it is a projection, point, or sequence and whether the noise scale matches that choice. Then ask whether the decoder has the correct priors and constraints. Finally compare effective code rate and energy with the model's applicable limit; “below capacity” alone predicts neither error rates nor decoding cost at the chosen finite length.

## 8.10 Fixing a false-alarm budget before optimizing power

A Neyman–Pearson test maximizes detection probability subject to a specified false-alarm budget. It accepts H₁ at the observations with the greatest likelihood ratio, setting the boundary so the total H₀ probability is within budget. For a discrete boundary with positive mass, randomizing at the threshold may attain the exact budget. If a highly indicative observation happens under H₀ with probability 0.03 and the next one with probability 0.04, accepting the first always and the second half the time spends a budget of 0.05.

## 8.11 Original practice and answers

- **Which prior makes the threshold in §8.3.2 move up?** Increase the prior of the lower-amplitude symbol: classifying a reading as the higher symbol then needs stronger evidence.
- **Two branches overlap in the received waveform. Why can a symbol slicer lose information?** It ignores the common constraints across observations. The candidate is a path, and neighboring outputs can jointly distinguish symbols that one output alone cannot.
- **Does distance two promise one-error correction?** No; radius-one balls around words at distance two intersect. It does promise detection of a single hard flip in a membership test.
