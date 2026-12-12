# 2. Lossless coding for discrete observations

The source coder trades representation length against a decoder contract. A bound such as entropy predicts average storage under a model; it does not promise savings on every individual trace. Unless otherwise stated, lengths and entropy use binary logarithms.

## 2.1 Setting up the source coding problem

A lossless code maps each source symbol or block to a representation that can be reversed. The decoder must know the alphabet and mapping, or a rule for recovering them. With one million tiny payloads, a per-payload dictionary may cost more than any bit savings; a shared or adaptive model can have a better end-to-end budget.

## 2.2 When every symbol gets the same number of bits

An alphabet of M options needs ⌈log₂ M⌉ bits in a symbolwise fixed-length binary representation. Six labels therefore take 3 bits with two unused labels. Encoding two together needs ⌈log₂ 36⌉=6 bits, but four together need ⌈log₂ 1296⌉=11, or 2.75 per label. Fixed length simplifies indexing and parallel lookup. Blocking reduces integer rounding overhead but adds buffering and can complicate error recovery.

## 2.3 Letting different symbols use different lengths

Choose short words for frequent symbols and pay longer lengths for rare ones. Raw concatenation does not preserve boundaries unless the code has the appropriate decoding property. Budget the maximum or tail of output length separately from the expectation when a transmitter serves compressed packets at fixed rate.

### 2.3.1 Can an entire concatenation be decoded uniquely?

Unique decodability means no two different finite symbol strings share the same concatenated bit string. Distinct codewords alone do not suffice: words 0 and 00 make 00 ambiguous. The set {0, 01} is uniquely decodable even though it is not prefix-free: each 1 must be paired with its preceding 0, and the other zeros stand alone. That decoder may need to look ahead instead of delivering a symbol immediately.

### 2.3.2 Instantaneous recognition with a prefix tree

If no codeword starts with an entire other codeword, recognizing a leaf ends the current symbol without waiting for later bits. For {0, 10, 110, 111}, read 101100 as 10 | 110 | 0. A prefix tree is useful when serial input must emit symbols promptly. A corrupted bit can still change later codeword boundaries, so prefix freedom is neither framing redundancy nor error correction.

### 2.3.3 The available space in a binary tree

A length-ℓ leaf reserves fraction 2⁻ˡ of the descendants at any common depth at least ℓ. Distinct prefix leaves reserve disjoint fractions, so Σ 2⁻ˡ ≤ 1. Conversely any positive integer length list satisfying the inequality can be placed in a prefix tree, allocating shallow leaves first. Lengths 1,2,3,3 use the whole tree; lengths 1,2,2,3 require 9/8 of it and cannot work.

## 2.4 Attaching probabilities to messages

A probability model lets us optimize expected length, L=Σ pᵢℓᵢ. The optimizer is only as relevant as the distribution it was tuned on: a firmware release can turn yesterday's infrequent error message into today's dominant workload. If decoder and encoder share a table trained on q but inputs follow p, ideal lengths −log₂ q incur cross-entropy H(p)+D(p∥q). Assign a fallback for symbols with q=0 before deployment.

### 2.4.1 What the memoryless assumption buys

For independent, identically distributed symbols, the probability of a block is the product of its symbol probabilities. For binary p(1)=1/8, block 100 has probability (1/8)(7/8)²=49/512. The assumption reduces table-building complexity, but misses repeated or regime-dependent patterns. Check lag dependence rather than inferring independence from single-symbol histograms.

## 2.5 Minimizing the average prefix length

The objective is a weighted sum of integral depths with a Kraft budget. Low-weight symbols can sacrifice depth to save bits on high-weight ones. With four probabilities (1/2,1/4,1/8,1/8), lengths (1,2,3,3) use the entire budget and yield L=1.75 bits, better than uniform 2 bits per symbol on average. The rare symbols still expand.

### 2.5.1 Relaxing integer lengths to expose the optimum

Set qᵢ=2⁻ˡⁱ and first allow real lengths. Because reducing lengths improves L, the relaxed optimum spends all Kraft mass. The derivative of −Σ pᵢ log₂ qᵢ under Σqᵢ=1 yields qᵢ=pᵢ for strictly positive probabilities. Equivalently L=H(p)+D(p∥q) ≥ H(p). The relaxed solution tells you what irregular lengths to aim at, not how to place fractional bits directly in a tree.

### 2.5.2 Turning entropy into lower and upper bounds

For a finite positive-probability alphabet with more than one symbol, ℓᵢ=⌈−log₂ pᵢ⌉ is feasible by Kraft and gives H ≤ Lopt < H+1. If the probabilities are powers of 1/2 and their sum is one, their ideal lengths are integers and the entropy bound is tight. If coding a block of n memoryless symbols, the same one-bit rounding loss is per block, not per symbol.

### 2.5.3 Building the optimal binary tree by merging

Huffman merging repeatedly combines the two least-probable nodes; the merged probability is the sum. In an optimal full binary tree an interchangeable least-likely pair can occupy deepest sibling leaves, so reducing this pair to its parent preserves the structure of the smaller optimal problem. For weights 4,3,2,1, merge 1+2, then the two 3-weight items, then 4+6: depths are 1,2,3,3. The sum of merge weights (3+6+10) gives 19 encoded bits per 10 weighted symbols, before table overhead. Tie rules can yield different optimal codebooks; make them explicit when reproducibility matters.

## 2.6 Improving the length bound by blocking

Entropy adds across independent symbols, while integer depth is charged once per coded block. At p(1)=1/8, the information bound is about 0.544 bits/symbol although a one-symbol binary prefix code takes one bit. A length-8 optimal block prefix code has mean below (8H+1)/8≈0.669 bits/symbol, ignoring model signaling and finite-message padding. A larger block increases the number of possible leaves and delays the first output.

### 2.6.1 Distinguish input block size from encoded length

In fixed-to-variable coding every codeword represents the same number n of source symbols, but codewords have different bit lengths. Known block size does not itself mark coded boundaries; the prefix property or explicit framing does. A table over a ternary source at n=12 has 3¹²=531,441 potential blocks, a reminder that a favorable theoretical rate need not make a lookup table practical.

## 2.7 What is typical over long blocks?

Typicality is a statement about high-probability samples, not all sequences. Rate can be defined with different reliability contracts: always lossless and variable length, or fixed length with a small probability of a failed reconstruction. Track which contract a theorem is establishing.

### 2.7.1 Averaging information per symbol

For a finite memoryless source with positive support, self-information I=−log₂p(X) has finite variance σ². The n-symbol mean converges in probability to H; Chebyshev bounds deviations ≥ε by σ²/(nε²). This supports long-block arguments even when the code is not modeled as a Gaussian fluctuation. It does not guarantee a useful bound for a tiny packet.

### 2.7.2 Approximate equipartition in the likely region

For an ε-typical length-n block its probability lies between 2⁻ⁿ⁽ᴴ⁺ᵋ⁾ and 2⁻ⁿ⁽ᴴ⁻ᵋ⁾. If the typical set has mass ≥1−δ, its size is between (1−δ)2ⁿ⁽ᴴ⁻ᵋ⁾ and 2ⁿ⁽ᴴ⁺ᵋ⁾. It need not include the individually most likely block; e.g., an all-zero sequence under a biased Bernoulli source can be too likely per block but very rare as a collection of one.

### 2.7.3 Interpreting source coding rates above and below entropy

At rate H+ε, a fixed-length index can cover a typical set for large n with small overflow/failure probability. At rate below H, the set of indexed blocks has exponentially too few members to capture much typical probability. An always-lossless implementation cannot drop atypical blocks: use variable length and reserve an escape path. A fixed-width field can carry at most 2ᴮ distinct messages whether or not probability estimates say most other messages are unlikely.

### 2.7.4 Why a larger class of codes cannot erase the entropy limit

The McMillan inequality extends the same length bound to uniquely decodable symbol codes. One route: for k concatenated words, each length-j output is distinct, so its total Kraft weight at that length is at most one. The kth power of the one-word Kraft sum is thus at most 1+k times the range scale of possible bit lengths, growing at most linearly in k; a Kraft sum above one would grow exponentially. With no unique-decoding, prefix, or external framing assumptions, naked bit strings of different lengths carry additional information through their lengths. A one-shot injective mapping is not a counterexample unless that side information is also accounted for.

## 2.8 Compression when the source remembers its past

A first-order Markov model specifies the next-symbol distribution from the previous state. For a stationary symmetric binary chain that flips with probability 0.05, each marginal is fair but the transition uncertainty h₂(0.05)≈0.286 bits/symbol. This is the difference between not knowing the first bit and not knowing whether it changes. Use such a model when measured transitions are stable at the fidelity you need.

### 2.8.1 Coding from a known context

The decoder can use the most recently decoded symbol to choose the same context as the encoder. With a fixed two-symbol context alphabet, a separate binary prefix code for each single next symbol still needs one bit; block or range coding is needed to realize fractional average savings. Initial state, sent model, resets, and repair after a bad symbol all count in the system design.

### 2.8.2 Conditional entropy and the rate of a process

For a stationary first-order chain with stationary distribution π and transition rows Pᵢ, the entropy rate is ΣπᵢH(Pᵢ). By chain rule, H(X₁,…,Xₙ)=H(X₁)+Σⱼ≥₂ H(Xⱼ|Xⱼ₋₁), so the first-symbol term vanishes per symbol as n grows. Conditioning reduces entropy in the average, not necessarily for every observed context; rare contexts can be less predictable than the unconditioned mixture.

## 2.9 Learning patterns without a preinstalled probability model

Lempel–Ziv methods use repeated substrings to represent predictable data without sending a fixed probability table. “Universal” is asymptotic under source and implementation assumptions, not a promise to beat Huffman on every file. An incompressible input can expand because metadata is still represented.

### 2.9.1 Referring backward into a sliding window

An LZ77-style encoder searches already decoded text for a match and emits a backward distance and length, or a literal. After the prefix `ABCD`, a second `ABCD` can use (distance 4,length 4). The decoder sees the same prefix and reconstructs the same match. Define how literal/match tags, window limits, and overlapping copies work; emitted matches must fit resource and output-size budgets.

### 2.9.2 How recurrence translates into a good code

Under suitable ergodic models, a typical length-n pattern has probability roughly 2⁻ⁿᴴ, so the scale on which repeats appear grows exponentially with n. Conversely the useful match length grows on the order of log₂(window)/H in appropriate asymptotic regimes. Encoding a window index then spends on the order of H bits per represented symbol before lower-order overhead. Correlations between match locations and concrete dictionary limits prevent treating this intuition as an exact finite-window formula.

### 2.9.3 Practical tradeoffs in dictionary matching

A long window can find repeated headers across records but costs memory and match-search effort; a short window can be adequate for periodic local structures. A greedy longest match need not give the smallest bit count when distances and lengths have nonuniform token costs. Chunk resets trade ratio for latency, independent decoding, and bounded error propagation.

## 2.10 Choosing a lossless coding strategy

Fixed width is a sound baseline for uniform high-entropy labels or random access. Prefix coding suits modest alphabets and clear symbol probabilities. Context models exploit predictable transitions; dictionaries exploit repeated phrases. Compare the whole file or packet stream, including model signaling, framing, and worst-case expansion. An unchanged source entropy can coexist with different latencies and sizes in real implementations.

## 2.11 Original practice checks

**Q.** A source has probabilities (0.60,0.25,0.15). What binary prefix lengths does Huffman choose, and how many bits are used on average?  
**A.** Merge 0.25 and 0.15. The 0.60 word has length 1, the others length 2, so L=1.40. The entropy is about 1.353, consistent with the bound.

**Q.** A two-state chain starts in equilibrium, with P(1|0)=0.2 and P(0|1)=0.6. What is its entropy rate?  
**A.** π₀×0.2=π₁×0.6 gives π=(0.75,0.25). Hence 0.75h₂(0.2)+0.25h₂(0.6)≈0.784 bits per transition, below h₂(0.25)≈0.811 for a marginal-only model.

**Q.** Explain how a compressor with mean length 1.4 on a source with 2-bit fixed width can increase the final on-disk size.  
**A.** Expected savings apply to many modeled input symbols. A short or atypical trace and a table, framing, or padding charge can more than cancel those savings.
