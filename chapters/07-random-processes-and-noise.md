# 7. Modeling receiver noise with random processes

A single variance is insufficient to describe what a receive filter observes. Noise at different times may be dependent; the receiver's integrals combine those times. This chapter builds the connection from time-domain covariance to the noise coordinates that enter a detector.

## 7.1 Why the randomness must be indexed

Each realization of a noisy waveform is a function of time. A random process represents all realizations and their probability law. The goal is not to predict the exact noise sample, but to compute the distribution of the observations that carry decisions.

## 7.2 Defining random waveforms

A process X(t) is a family of random variables indexed by t. A sample path fixes the experiment outcome and varies t. A finite-dimensional distribution fixes times t₁,…,tₖ and describes the joint law of the values there. Pointwise variance alone does not tell you how a sum of those values behaves.

### 7.2.1 Models that expose different kinds of dependence

For X(t)=Acos(ωt) with random amplitude A, knowing one value where cosine is nonzero determines all others. A Poisson counting process instead has random increments and dependent cumulative counts. A pulse train with independent symbol amplitudes can have correlated waveform values because adjacent samples overlap the same pulses.

### 7.2.2 Separating mean and covariance

Write m(t)=E[X(t)] and K(t,s)=E[(X(t)−m(t))(X(s)−m(s))*]. The autocorrelation equals covariance plus m(t)m(s)*. For the random amplitude cosine model with Var(A)=4, K(t,s)=4cos(ωt)cos(ωs); at t=s it need not be constant. Subtract a bias before using covariance to diagnose correlation or noise power.

### 7.2.3 Deciding when an additive model is adequate

Write Y(t)=X(t)+Z(t) after absorbing any deterministic channel response into X. Independence is a separate assumption. It can fit thermal receiver noise but not necessarily quantization error, clipping, or gain fluctuations. In a signal-dependent sensor, observe conditional noise variance at several signal levels before assuming one additive independent law.

## 7.3 From Gaussian samples to Gaussian vectors

A vector is jointly Gaussian if every linear combination is Gaussian (possibly deterministic). Marginal Gaussians alone do not imply this property. A process is Gaussian when each finite vector of its samples is jointly Gaussian. This is useful because mean and covariance then determine the entire finite-dimensional law.

### 7.3.1 Reading covariance as variance in a direction

In a real vector, Kᵢⱼ=Cov(Xᵢ,Xⱼ) and Var(aᵀX)=aᵀKa. For K=[[2,1],[1,2]], the unit sum direction has variance 3 and the unit difference direction has variance 1. In a jointly Gaussian vector, zero cross covariance means independence, but the implication need not hold outside that family.

### 7.3.2 Understanding the full-rank density

For positive definite K in d real dimensions, the density has normalizer (2π)^(−d/2)det(K)^(−1/2) and exponent −(x−m)ᵀK⁻¹(x−m)/2. With singular K the same Gaussian law may be supported on a lower-dimensional affine subspace, so there is no ordinary d-dimensional density. Use the nonzero eigenspace for inference or simulation in that case.

### 7.3.3 Seeing correlation in two dimensions

For equal variances σ² and correlation ρ, eigendirections are the sum and difference axes, with variances σ²(1+ρ) and σ²(1−ρ). At σ²=4 and ρ=0.75 they are 7 and 1. The density has an elongated ellipse along the sum axis. Whitening rescales those directions separately rather than dividing both measured coordinates by the same number.

### 7.3.4 What an orthogonal transformation preserves

For Z=AW and AᵀA=I, covariance becomes AK₍W₎Aᵀ while lengths and ordinary volume are preserved. If W has IID centered Gaussian coordinates of variance σ², Z has the same law. Unequal input variances rotate the covariance ellipse and generally create correlations in the new coordinate axes.

### 7.3.5 Expressing density along principal axes

Diagonalize K=UΛUᵀ and let v=Uᵀ(x−m). The exponent becomes −Σᵢ vᵢ²/(2λᵢ), and log determinant is Σᵢ log λᵢ. A common simulation pattern starts with independent standard normals, scales by √λᵢ, then rotates with U. Keep tiny modeled eigenvalues and numerical rounding distinct when diagnosing an ill-conditioned covariance.

### 7.3.6 Using characteristic functions

With angular convention E[eʲᵘᵀˣ], a Gaussian vector has characteristic function exp(juᵀm−uᵀKu/2). A linear map sends the argument through its transpose. Independent sums multiply characteristic functions, yielding means and covariances that add in the Gaussian case. Characteristic functions remain well defined even for singular distributions.

## 7.4 Connecting waveform statistics to filter outputs

A linear functional takes one weighted measurement, such as Y=∫g*(t)X(t)dt. A filter gives a family of such measurements with shifted kernels. The distinction matters: decision statistics are finite collections of outputs even if the underlying random waveform is continuous.

### 7.4.1 Building Gaussian processes from coordinates

Take orthonormal φᵢ and jointly Gaussian coefficients Aᵢ. Finite sums X(t)=ΣᵢAᵢφᵢ(t) are Gaussian; for infinite expansions check existence of the relevant mean-square limits. If independent Aᵢ have variances λᵢ, the covariance kernel is Σᵢ λᵢφᵢ(t)φᵢ*(s). The expansion makes simulation practical when a finite number of important modes suffice.

### 7.4.2 Filtering preserves the Gaussian family

A linear filter applied to a Gaussian process produces Gaussian outputs whenever the integrals are well defined, including through suitable mean-square limits. For example, averaging three independent N(0,9) samples yields N(0,3). Filtering a Gaussian waveform and then clipping it does not preserve that guarantee: the clipping is nonlinear.

### 7.4.3 Calculating the resulting covariance

For Y=⟨g,X⟩ and V=⟨h,X⟩, their covariance is ∬g*(t)K(t,s)h(s) dt ds. In sampled form it is gᴴKh. For two equally weighted real observations with variance 4 and covariance 2, the variance of their average is (4+2+2+4)/4=3. The IID shortcut would give 2 and understate noise.

## 7.5 Which statistics can ignore the time origin?

Strict stationarity means the whole finite-dimensional distribution is invariant under a common time shift. Wide-sense stationarity needs only constant mean and covariance that depends on the lag. These notions concern ensemble laws; either can hold even if one realization's time average is a poor ensemble estimate.

### 7.5.1 Exploiting lag-only covariance

For zero-mean X(t)=Acos(ωt)+Bsin(ωt), with uncorrelated A and B of equal variance σ², the covariance is σ²cos[ω(t−s)] and the process is WSS. If A and B are jointly Gaussian this is also strictly stationary; arbitrary independent amplitude laws may not have the rotational symmetry required for that stronger conclusion.

### 7.5.2 Using stationarity as an approximation

An experiment begins and ends; ideal stationary models often extend to all time. Treat a measurement window as effectively WSS when the mean and lag covariance across times relevant to the receiver match a WSS model to the required accuracy. Exclude filter startup or changes in hardware operating state. A physical reset during the integration interval can invalidate the approximation even if long segments on both sides look stationary.

### 7.5.3 Restricting the measurement to the model's valid window

A weighted integral only depends on the covariance where both weights have appreciable support. If the receive kernel is concentrated inside a stable window, a lag-only model can approximate its variance. A kernel with long, slow tails can still depend on early transient data. Truncate or bound that contribution before interpreting a predicted variance.

### 7.5.4 Checking filter transients at the edges

A time-invariant filter preserves WSS under the usual stability and finite-power assumptions when its input is WSS over the needed times. An FIR with M taps needs M−1 past samples; if samples before time zero are forced to zero, initial outputs lack that history. Judge steady-state predictions only after a full effective filter window, and use the exact boundary model when the beginning is important.

## 7.6 Describing noise by frequency

For a WSS process, the power spectral density is the Fourier transform of autocorrelation when a density exists, or more generally a spectral measure. An LTI filter with response H multiplies that spectrum by |H|². For a zero-mean process with two-sided PSD 0.02 across a passed interval of width 50 Hz and ideal unity gain, output power is 1 in the corresponding squared units. A discrete spectral line needs a measure, not just an ordinary PSD value.

## 7.7 Idealizing flat noise

Real white Gaussian noise with two-sided density N₀/2 has covariance (N₀/2)δ(t−s) in the generalized sense. It is not an ordinary waveform of finite point variance; its projections onto square-integrable real kernels are well defined. A unit-energy projection has variance N₀/2 and orthonormal projections are independent. This receiver-view statement is what matters for the detection model.

### 7.7.1 Approximating white noise by bandlimited samples

Generate independent Gaussian coefficients on orthonormal sinc shifts for a flat bounded band. At sample spacing 1/(2B), unnormalized exact Nyquist samples have variance N₀B for the real two-sided density N₀/2 on [−B,B]. Increasing B approximates ideal white noise for a fixed set of receiver kernels if their energy outside [−B,B] becomes negligible. Simply increasing a discretization rate while holding sample variance fixed changes the implied PSD.

### 7.7.2 Noise generated by random arrival events

For a Poisson shot-noise process X(t)=Σᵢh(t−Tᵢ) with arrival rate λ and deterministic pulse h, the mean is λ∫h and the centered spectrum is λ|H(f)|² under the relevant integrability conditions. An impulse-like h approximates flat noise over a limited band. A high overlap count can make a Gaussian approximation reasonable; sparse events can have heavy-looking spikes and strongly non-Gaussian finite-window counts.

## 7.8 Passing noise through the demodulator

The same mixing, filtering and projections that return symbols also determine which noise components are present. A real passband AWGN observation reduced onto two real orthonormal quadratures supplies independent variance N₀/2 per axis. Correlated front-end noise or an uncorrected I/Q imbalance can break the circular complex model, even if the original thermal source was white.

### 7.8.1 Accounting for real and complex variance

For proper centered complex Gaussian Z=X+jY with independent X,Y of equal variance v, E|Z|²=2v and E[Z²]=0. Under the normalized quadrature convention, v=N₀/2 and the complex variance is N₀. For vectors, track the Hermitian covariance E[ZZᴴ]; an improper vector also needs the pseudo-covariance E[ZZᵀ]. Do not take a complex variance and apply it separately to both real axes.

## 7.9 Defining the SNR before comparing it

Specify whether the numerator is waveform power, symbol energy Eₛ, or bit energy Eᵦ; specify noise bandwidth or coordinate noise variance. For uncoded QPSK Eₛ=2Eᵦ. Real matched-filter coordinate noise has variance N₀/2, while two quadratures together contribute expected noise energy N₀. Thus Eₛ/N₀=6 corresponds to Eᵦ/N₀=3 (about 4.77 dB), not 6 dB. A code or pilot overhead changes how energy per information bit is counted.

## 7.10 A checklist for the noise model

Identify the sample window and reference plane, estimate mean and covariance, perform the receive projections, then choose the joint law appropriate to those outputs. The Gaussian assumption promotes uncorrelated projections to independent ones; stationarity turns a two-time kernel into a function of lag; whiteness makes projection variance depend only on kernel energy. These are three different assumptions.

## 7.11 Optional derivations and representations

The same process can be studied by selecting coordinates on an interval. A Fourier basis is convenient for stationary or periodic models; the covariance eigenbasis is optimal for representing a fixed process with a small number of modes.

### 7.11.1 Structural tests for a covariance matrix

A covariance matrix is Hermitian positive semidefinite because every quadratic form is a variance. For a real 2×2 covariance, |K₁₂|≤√(K₁₁K₂₂). A claimed matrix [[1,2],[2,1]] violates this directly; its negative eigenvalue would imply a negative variance. A minimum-eigenvalue check can flag inconsistent measurement or rounding before whitening.

### 7.11.2 Fourier coordinates of a finite window

On [0,L], take φₖ(t)=exp(j2πkt/L)/√L and coefficients Xₖ=⟨φₖ,X⟩. A real signal has conjugate-paired coefficients. Window truncation is multiplication in time, so energy from a spectral component between bins spreads across coefficients. This is why finite observation differs from an infinite-time frequency decomposition.

### 7.11.3 When Fourier coefficients decorrelate

The covariance in these coordinates is ⟨φₖ,Kφₗ⟩. A circular lag kernel on a full period makes Fourier modes eigenfunctions and off-diagonal covariances vanish. A mere cutout from an ordinary WSS process does not generally yield exact independence of bins. Approximate decorrelation may improve for long windows, depending on spectrum and windowing.

### 7.11.4 Covariance-adapted coordinates

Choose eigenfunctions of the covariance operator, or eigenvectors of a finite sampled covariance matrix. Coefficients are uncorrelated and have variances equal to the eigenvalues; Gaussian coefficients are then independent. If eigenvalues are 9, 4 and 1, retaining the first two modes minimizes rank-two mean-square approximation error to 1 under the model. That compression objective does not guarantee retention of every low-variance feature useful for classification.

## 7.12 Practice: filter noise in the correct units

**Q.** A unit-energy real matched filter projects WGN with N₀=0.4. What changes if the filter kernel is doubled? **A.** The projection variance starts at 0.2 and becomes 0.8. Both signal amplitude and noise standard deviation double, so the sample SNR is unchanged by this gain alone.

**Q.** Two uncorrelated coordinates each have variance 1. Are they independent? **A.** Yes if the pair is jointly Gaussian. In general take X standard normal and Y=SX with independent equiprobable sign S: covariance is zero but |X|=|Y| always.
