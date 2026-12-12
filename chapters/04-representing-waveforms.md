# 4. Representing source and channel waveforms

There are three operations to keep separate: representing a waveform by coordinates, throwing away precision in those coordinates, and transmitting the resulting symbols on a physical channel. The first can be exact under the right hypotheses. The other two involve distortion, noise, finite implementation resources, or some combination of those.

## 4.1 From a continuous signal to a digital link

A continuous waveform is an object indexed by all real times; a sampled waveform is a sequence; a quantized sequence takes values from a prescribed set. For example, taking one sample each millisecond is sampling, mapping its value to a 12-bit integer is quantization, and sending that integer as a series of pulses is modulation. Keeping the operations separate makes a distortion budget interpretable: a receiver could decode every transmitted bit correctly and still reconstruct the wrong analog shape because of aliasing before encoding.

### 4.1.1 Choosing coordinates for analog data

For a slowly varying pressure sensor, regularly spaced samples of an appropriately low-pass-filtered signal may be natural. For a measurement block that is approximately a sum of tones, Fourier coefficients may concentrate the same useful information in fewer coordinates. A representation does not create compression on its own: savings result when the distribution and error criterion make it possible to give some coordinates fewer bits without harming useful content. Blockwise coding also trades latency for the chance to exploit structure inside a longer recording.

### 4.1.2 Turning digital symbols into analog inputs

The transmitter synthesizes an analog signal compatible with the channel. In a pulse expansion s(t) = ∑ aₖ p(t−kT), the symbol interval T sets the production rate while p determines spectrum, temporal overlap, and what the receiver can extract. The receiver may estimate coordinates after filtering rather than simply read the waveform's voltage at arbitrary times. A pulse that works for an ideal low-pass channel may not preserve discriminability through an actual channel with distortion or noise.

## 4.2 Fourier coordinates on a finite interval

On a block of duration T, let eₖ(t) = exp(2πikt/T), where k is an integer. The coefficient cₖ = T⁻¹∫ u(t) exp(−2πikt/T) dt, integrated over the block, measures alignment with that harmonic. Integrating exp(2πi(k−ℓ)t/T) over a full block gives zero unless k=ℓ; this is why distinct terms do not interfere in the energy calculation. The harmonic grid 1/T is a property of the coordinate system, not a claim that the original signal is physically periodic outside the block.

### 4.2.1 Energy and the cost of dropping a coordinate

For the convention above, ∫|u(t)|²dt = T∑|cₖ|². Likewise, if u and v are represented with coefficient sequences c and d, the difference energy is T∑|cₖ−dₖ|². On a two-second block, u(t) = 1 + 3 cos(2πt) has coefficients 1 at k=0 and 1.5 at k=±2. Its total energy is 2(1 + 2·1.5²) = 11. Keeping only the constant costs 9 units of energy; changing only the constant from 1 to 0.9 costs 0.02. This identity ranks errors in the same physical units before and after projection.

## 4.3 Length, integration, and finite-energy signals

Lebesgue integration supplies an energy notion for waveforms that need not be piecewise smooth. It is especially useful when limits of approximations are ordinary in mean square but irregular pointwise. The norm ∥u∥₂ depends on values over sets of positive measure; values on measure-zero sets do not affect it. As a result, a waveform represented by an L² equivalence class still needs a suitable representative when a problem asks for its exact value at an instant.

### 4.3.1 Length of combined intervals

Merge overlaps before adding interval lengths. For instance, the union of [−0.4,0.1] and [−0.1,0.3] has length 0.7, not 0.9. When intervals are disjoint, their lengths add; changing endpoints between open and closed does not change length. The same observation avoids double-counting time in a piecewise energy calculation.

### 4.3.2 Covering more general subsets

The outer measure of a set is the infimum of the sums of lengths of countable interval covers. The rationals inside a one-second block are dense but have measure zero: enumerate them q₁,q₂,… and cover qₙ by an interval of length ε·2⁻ⁿ. The total can be made arbitrarily small. Topological density is therefore not a measure of how much observation time a set occupies.

### 4.3.3 Integrating a measurable waveform

A waveform is measurable if inverse images of Borel sets are measurable. Integration for nonnegative functions can be obtained from below by simple functions; signed and complex functions then require the relevant integrability conditions. For a waveform equal to 2 on a measurable set of length 0.1 and 0 elsewhere, the integral is 0.2, while the energy is 0.4. Neither depends on the set being a single contiguous interval.

### 4.3.4 Operations that preserve measurability

Sums, products, magnitudes, measurable compositions with Borel functions, and pointwise limits of measurable functions preserve measurability where defined. Filtering a design proof through such closure rules is more reliable than assuming every formula has inherited all needed regularity. For example, the clipping map to [−1,1] is continuous, so clipping a measurable ADC input gives another measurable waveform; if it is supported on a finite block, it has finite energy because it is bounded there.

### 4.3.5 Absolute integrability versus square integrability

For a block of length T, Cauchy–Schwarz gives ∥u∥₁ ≤ √T∥u∥₂. The converse fails: t⁻³⁄⁴ on (0,1] is absolutely integrable, but its squared magnitude t⁻³⁄² has infinite integral. Finiteness of a waveform's signed or absolute area is therefore not enough for a finite-energy reconstruction bound.

## 4.4 What Fourier expansion guarantees for L²

The complex exponentials on a finite block are complete in L². Partial sums with increasing symmetric frequency range converge in mean-square norm, and the residual energy is exactly T times the omitted squared coefficient magnitudes. This does not promise convergence at every point: for example, modifying u at a single instant cannot change any coefficient. To discuss a pointwise trace or a jump, one must state regularity and the representative separately.

### 4.4.1 Local sinusoidal coordinates by time block

Divide the time axis into disjoint blocks of length T and use Fourier coordinates independently in each. The basis atoms are sinusoids confined to a block; they are orthogonal across blocks by disjoint support and within a block by harmonic spacing. This allows the encoder to finish a block without waiting for the whole signal. A short block tracks transients with less latency, but its widely spaced harmonics offer less finely resolved frequency coordinates. Sharp time windows also have frequency sidelobes.

## 4.5 Frequency transforms for finite-energy waveforms

Use the transform U(f) = ∫u(t)exp(−2πift) dt and inverse with the positive exponent. A delay τ multiplies U by exp(−2πifτ), while multiplication by exp(2πif₀t) translates U to U(f−f₀). Neither change affects energy. This convention uses f in cycles per second; swapping in angular frequency without the correct 2π factor changes the result.

### 4.5.1 Integration on the whole line changes the assumptions

The whole line has infinite measure, so L² need not imply L¹. For instance, 1/(1+|t|) is square integrable but not absolutely integrable. Restricting it to finite intervals gives convenient approximations for energy arguments, but the absolute integral of the full waveform is still infinite. Norm convergence must not be substituted for pointwise convergence of improper integrals.

### 4.5.2 Defining the transform by a norm limit

Start with L¹∩L², where the usual transform integral is available. Approximate an arbitrary L² signal in norm by elements of that class and extend the Fourier transform using energy preservation. Their transformed sequence converges in L² to a result independent of the approximants. This is appropriate for comparing reconstructed waveforms by energy; a formula evaluated at one exact frequency may require additional conditions.

## 4.6 Sampling as a frequency-domain coordinate change

A band-limited finite-energy waveform has a spectrum supported on a finite interval. Representing that spectrum with a Fourier series converts it into a sequence of time samples. The sample interval comes from bandwidth, whereas the accuracy of finite-length approximations additionally depends on the waveform, filters, and retained samples.

### 4.6.1 The DTFT between a sequence and a frequency interval

For sample spacing T, the DTFT of x[k] is X(f) = ∑x[k] exp(−2πifkT), periodic with period 1/T. With ℓ² sequences the interpretation is in L² on one period, even when the sum is not absolutely convergent. For x[0]=1, x[1]=−1 and all other samples zero, X(f)=1−exp(−2πifT); it vanishes at DC and has magnitude 2 at f=1/(2T). Conversely x[k] = T∫ X(f)exp(2πifkT)df over one period.

### 4.6.2 Recovering the band-limited representative

Let sinc(x) = sin(πx)/(πx), with sinc(0)=1. If a continuous L² waveform u has Fourier support inside [−W,W] and T=1/(2W), it has the expansion u(t)=∑u(kT)sinc(t/T−k). The orthogonality of shifted sinc functions gives ∥u∥₂²=T∑|u(kT)|². Continuity fixes the representative and guarantees that the specified sample values are meaningful. Infinite sinc synthesis is an idealization; a receiver using a finite filter introduces approximation error.

### 4.6.3 Source coding after sampling

When both signals occupy the same allowed band and use the cardinal grid, waveform error energy is T∑|u(kT)−v(kT)|². For T=0.001 s and only three sample errors, 0.1, −0.2, 0.1, the ideal reconstructed energy loss is 0.00006 in amplitude²·seconds. This lets a discrete quantizer optimize a waveform mean-square criterion. It does not account for aliasing of unsuppressed input frequencies or truncated interpolation.

### 4.6.4 Sampling a translated frequency slice

For a complex signal v supported in [Δ−W,Δ+W], downshift by Δ, apply baseband interpolation with T=1/(2W), then upshift. Equivalently, reconstruct v(t)=∑v(kT)sinc(t/T−k)exp(2πiΔ(t−kT)). This result exploits the width of one complex slice, not the highest absolute frequency. A real bandpass signal has a conjugate mirror band; real bandpass undersampling needs a placement plan that prevents the two images from overlapping.

## 4.7 Spectral slices and what aliases when they overlap

A broadband waveform can be decomposed into disjoint spectral slices and individually sampled. By contrast, if a wideband signal is sampled with a single grid as if it occupied one slice, contributions from different slices may produce the same sample sequence. The distinction matters when estimating whether a low-rate acquisition path loses information.

### 4.7.1 Window the spectrum and translate sinc pulses

With spacing T, partition the spectrum into slices of width 1/T centered at m/T. Within slice m, shifted sinc functions modulated by exp(2πimt/T) give orthogonal degrees of freedom; across m the spectra are disjoint. This is the dual of the blockwise sinusoid expansion: one basis uses compact time support, the other compact frequency support. Partial expansions of arbitrary broadband finite-energy waveforms converge in L², but pointwise convergence of the complete multi-slice expansion need not follow.

### 4.7.2 Counting useful coordinates

A real baseband signal confined to [−W,W] has approximately 2WD real degrees of freedom over a duration D, ignoring edge effects. For example, a 3 kHz band observed over 20 ms suggests about 120 real coordinates. This is an effective count, not an exact finite-dimensional statement: exact band limitation and exact time limitation cannot both hold for a nonzero waveform. When leakage matters, the singular values of a time–frequency concentration operator say more than the count alone.

### 4.7.3 Aliases that share time samples

At Fs=10 kHz, cos(2π·7000·n/Fs) = cos(2π·3000·n/Fs) for every integer n because 7000 ≡ −3000 modulo Fs. Even noise-free samples cannot tell which tone was present. The sinusoids are a simple frequency-label illustration rather than finite-energy L² signals. The same ambiguity can be demonstrated with finite-energy frequency slices translated by integer multiples of Fs.

### 4.7.4 Aliases as added image spectra

If sufficient regularity permits ordinary point samples and the spectral sum is defined, sampling repeats shifted copies of the spectrum every Fs. On the base interval, the ideally reconstructed spectrum is the sum of U(f−mFs), with consistent scaling. Desired and unwanted contributions can add or cancel; an aliased signal is not necessarily just a higher-frequency component moved to one lower frequency independently. Put an anti-alias filter before sampling or increase the sampling rate; postprocessing alone cannot undo arbitrary overlap.

## 4.8 Which representation fits which job?

Use finite-block Fourier series to analyze or encode local spectral content. Use the Fourier transform to describe energy and spectrum on the whole line. Use sample coordinates and the DTFT when the signal fits a known band. First write the claim you need: equality in mean square, equality of continuous representatives, or an engineering approximation after filtering. Many incorrect sampling arguments switch those three claims midstream.

## 4.9 Why the underlying length calculus works

A proof needs a consistent notion of total length when intervals overlap and countably many pieces are involved. This section is useful when a proof invokes a probability-zero event, an integral limit, or an almost-everywhere identity and the exceptional cases might affect a later sample operation.

### 4.9.1 Countability and sparse exceptions

The Cartesian product of two countable sets is countable because one can enumerate its pairs along successive diagonals. Therefore all rational sample instants form only a countable set and have zero Lebesgue measure. Being able to alter values on that set without changing energy does not make those alterations irrelevant to a sampler.

### 4.9.2 Building a finite union from disjoint intervals

Sort the interval endpoints and track coverage on each consecutive segment. For [0,3], [2,5], and [7,8], this gives coverage of [0,5] and [7,8], length 6; the sum of lengths without merging would give 7. The procedure illustrates why a length definition on simple sets is independent of how those sets were originally listed.

### 4.9.3 Why countable interval covers are needed

Countable subadditivity states that the outer measure of the union is no larger than the sum of the individual outer measures. Proof idea: give each set a near-optimal cover with error ε·2⁻ⁿ and combine the covers; send ε to zero. For disjoint measurable sets one has equality, which is stronger and need not follow for arbitrary subsets merely from the covering argument.

### 4.9.4 Deciding when outer length is a measure

A set E is measurable if splitting any test set A by E preserves outer measure additively: m*(A)=m*(A∩E)+m*(A∖E). This criterion separates the general covering construction from the well-behaved measurable sets on which integration relies. In applications intervals, Borel sets and measure-zero exceptional subsets are within the Lebesgue framework; one should not assume every arbitrary subset is measurable.

## 4.10 Practice with answers

**Q.** At Fs=12 kHz, where does a real 8.5 kHz tone appear, and how can you prevent confusion with an actual tone there? **A.** Its discrete-time frequency corresponds to −3.5 kHz, hence its cosine appears at 3.5 kHz. Suppress energy outside the desired baseband before sampling, or sample sufficiently fast to keep the desired bands separate.

**Q.** What happens to continuous-waveform error if exactly one Nyquist-grid sample is wrong by δ? **A.** Under ideal band-limited reconstruction that sample contributes δ·sinc(t/T−k); its squared L² norm is T|δ|². On identical sample sequences the continuous L² representatives agree, but arbitrary almost-everywhere versions need not agree pointwise.
