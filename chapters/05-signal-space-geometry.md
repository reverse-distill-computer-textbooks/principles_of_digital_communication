# 5. Signal spaces and projection geometry

Coordinates in a well-chosen basis make comparisons between waveforms into comparisons between vectors. Energy becomes squared norm, correlation becomes inner product, and least-squares approximation becomes orthogonal projection. This is not a claim that every waveform is finitely generated; choose a finite signal subspace when it actually contains the candidate signals or when approximation is justified.

## 5.1 The algebra behind linear waveform models

A vector space is closed under addition and multiplication by scalars, with the usual associativity, identity, inverse, and distributivity laws. Finite-energy waveforms allow linear superposition. By contrast, the set of unit-energy signals is not a vector space: adding a vector to itself yields four times the energy. Knowing which mathematical object is linear prevents treating normalization or an ADC's clipping as linear operations.

### 5.1.1 Coordinates require a genuine basis

A list is a basis if it is linearly independent and spans the space. In a finite-dimensional space any basis has the same cardinality. For example (1,0), (1,2) span ℝ² and encode (3,4) as (1,2) in those basis coordinates. The coordinate values change with the basis, while the underlying vector does not. A third redundant vector would allow multiple coefficient descriptions unless a tie-breaking rule was imposed.

## 5.2 Inner products turn algebra into geometry

Use the convention ⟨x,y⟩ linear in its first argument and conjugate-linear in its second. It supplies ∥x∥²=⟨x,x⟩ and an orthogonality test ⟨x,y⟩=0. Cauchy–Schwarz bounds |⟨x,y⟩| by ∥x∥∥y∥. This interprets the largest possible noise-free matched response for a filter with fixed norm.

### 5.2.1 Real and complex coordinate spaces

For sampled real vectors, ⟨x,y⟩=∑xᵢyᵢ. For complex vectors, conjugate the second coordinate in each product. If x=(1,i), then ⟨x,x⟩=2, whereas an unconjugated dot product would give 0 and could not equal energy. Complex notation is especially useful for tracking phase in a baseband signal.

### 5.2.2 Fitting just one template

For nonzero template u, the orthogonal projection of x onto its span is u⟨x,u⟩/∥u∥². For x=(5,2) and u=(2,1), the multiplier is 12/5, the fit is (4.8,2.4), and the residual (0.2,−0.4) is perpendicular to u. Using the unnormalized correlation as the multiplier would fit the wrong amplitude. The denominator accounts for the template's energy, not for the degree of fit.

### 5.2.3 Inner products between waveforms

In L², ⟨x,y⟩=∫x(t)conj(y(t))dt. The integral exists by Cauchy–Schwarz, which also bounds the effect of any approximation error on a fixed template. For normalized g₁=√2 on [0,0.5) and g₂=√2 on [0.5,1), both zero elsewhere, their energies are 1 and their inner product is 0. Disjoint time support is sufficient but not necessary for orthogonality.

### 5.2.4 Distinguishing a subspace from a closed subspace

A subset is a subspace if any linear combination remains in it. A closed subspace also contains limits of its norm-convergent sequences. On an infinite interval, compactly supported finite-energy functions form a subspace but not a closed one: truncate a non-compact finite-energy exponential and let the window grow. Orthogonal projections onto a closed subspace in a Hilbert space exist for every vector; projecting onto a merely dense, nonclosed subspace can have a zero infimum error that no member attains.

## 5.3 Basis coordinates that decouple the fitting problem

An orthonormal set has unit norms and zero pairwise inner products. When it spans the desired subspace, each fitted coefficient can be obtained independently by one inner product. The proof is to subtract that linear combination from x and verify zero correlation against every basis member. The same idea explains why the projection minimizes squared error among all possible coefficient choices.

### 5.3.1 Projection onto several supported coordinates

For a finite orthonormal basis {uᵢ}, set p=∑⟨x,uᵢ⟩uᵢ. For x=(2,−1,4), u₁=(1,1,0)/√2 and u₂=(0,0,1), the projections sum to p=(0.5,0.5,4). The residual is (1.5,−1.5,0), with squared norm 4.5. Any other vector z in the subspace has squared error 4.5+∥p−z∥², because the two errors are orthogonal. This directly shows uniqueness.

### 5.3.2 Consequences for energy and comparison

Projection is linear and nonexpansive: ∥P(x−y)∥≤∥x−y∥. The sum of squared correlations with an orthonormal set cannot exceed ∥x∥² (Bessel's inequality). Equality occurs precisely when x belongs to the closed span. If a receiver compares candidates b₁ and b₂ that lie in one subspace, any observation component perpendicular to both contributes the same additive term to both squared distances and cannot change the nearest candidate.

### 5.3.3 Constructing orthonormal coordinates

Gram–Schmidt subtracts previous projections from each new vector and normalizes the nonzero residual. Starting from (1,1,0) and (1,0,1) produces u₁=(1,1,0)/√2 and u₂=(1,−1,2)/√6. A zero residual signals dependence rather than another axis. In finite-precision software nearly dependent vectors may require modified Gram–Schmidt with reorthogonalization, or a stable QR factorization.

### 5.3.4 Passing to countably many axes

Partial sums over an orthonormal sequence are Cauchy by Bessel's inequality. Completeness of L² yields a limit in the closed span; if the sequence is complete for all of the relevant space, Parseval gives equality between total signal energy and the sum of squared coefficients. Without completeness, the limit represents a projection rather than the original signal. This is why a large bank of perfectly orthogonal templates can still miss an entire signal component.

## 5.4 Use projection only after naming the subspace

A basis chosen for a modulation family can preserve all distances among its codewords, while an arbitrary dimension reduction can make different codewords coincide. To audit the model, reconstruct each intended candidate from its coefficients and measure its residual. Then distinguish loss due to the representation from noise, imperfect channel knowledge, and implementation error.

## 5.5 Three complementary proof ideas

The supplementary topics establish when transform coordinates conserve energy, explain sampling through Hilbert-space geometry, and refine the approximate count of time- and band-concentrated coordinates. Each answers a different question and needs a different set of assumptions.

### 5.5.1 Energy under the Fourier transform

Plancherel extends the Fourier transform to a unitary map on L² (with frequency in hertz and the paired ±2π convention). A proof strategy checks the isometry on a dense class where integrations are justified, then uses completeness to extend it uniquely. For u(t)=1 on [0,2) and zero elsewhere, U(f)=2exp(−2πif)sinc(2f). Its spectral squared integral is 2, equal to the energy calculated directly in time.

### 5.5.2 Sampling again as inner products

A band-limited subspace on [−1/(2T),1/(2T)] has an orthonormal time basis T⁻¹ᐟ²sinc(t/T−k). The coefficient for continuous representative u is √T·u(kT), by transforming to the frequency interval and using the inverse transform. Thus equal samples imply equal coordinates. For an out-of-band input, the simple sample values need not be the coefficients of its orthogonal low-pass projection: sampling can alias, whereas projecting discards out-of-band energy instead of folding it into the baseband.

### 5.5.3 Concentration when perfect localization is impossible

Time and band limitation do not commute. On the band-limited subspace, project onto a chosen time interval and then back onto the band; the resulting positive concentration operator has eigenvalues between 0 and 1. Its leading eigenfunctions are prolate spheroidal waveforms, ordered by decreasing fraction of energy inside the time window. For an eigenvalue 0.99, a unit-energy eigenfunction concentrates 0.99 energy units inside and 0.01 outside. Unlike a hard finite-dimensional cutoff, these eigenvalues expose a transition from usable to weakly concentrated coordinates.

## 5.6 Practice with answers

**Q.** An observation r has coordinates (3,−2) in a signal plane and an orthogonal residual of norm 5. Compare candidate coordinates (1,−2) and (3,1). **A.** The in-plane squared distances are 4 and 9; adding residual energy 25 gives 29 and 34. The winner is unchanged, although its absolute error is larger than the in-plane fit alone suggests.

**Q.** Which property is sufficient to get an orthogonal projector onto a space with infinitely many generators: that it is a subspace or that it is closed in the Hilbert norm? **A.** Closedness is sufficient. For a nonclosed span, project onto its closure; the minimizing vector can lie outside the original span.
