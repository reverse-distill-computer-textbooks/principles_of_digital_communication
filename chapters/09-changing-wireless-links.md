# 9. Digital links with propagation, motion, and fading

A wireless link is often unlike the fixed Gaussian-noise channel of Chapter 8. Even without a change in the emitted symbols, the phase, strength, and arrival times of replicas may change. The goal here is to choose the simplest model that predicts an ordinary link's receiver behavior.

## 9.1 Which features of the channel matter?

Check two questions independently: does the channel response change significantly **across the signal bandwidth**, and does it change significantly **over the observation time**? A single complex gain can describe a sufficiently narrow signal for a short interval. A wide or fast-varying case needs memory, time dependence, or both. “Wireless” is not enough to select the model.

## 9.2 Understanding propagation before selecting a model

Trace the mechanisms affecting amplitude and phase. Direct propagation provides a reference calculation; paths from reflections add delayed contributions; obstruction influences large-scale received power. What matters for reception is the sum of waveforms or complex amplitudes, not the sum of their magnitudes.

### 9.2.1 Fixed antennas in a direct-path model

In free space with far-field matched polarization, received power satisfies Pᵣ/Pₜ = GₜGᵣ(λ/(4πd))². Doubling separation in this model reduces received power to one quarter, about −6 dB. This is a reference for a simple path and fixed antenna gains, not a general law for every indoor or obstructed link.

### 9.2.2 Motion changes the received phase

For a received phase factor exp(−j2πd(t)/λ), its instantaneous frequency shift is −d′(t)/λ. Approaching an antenna reduces d and increases received frequency. At λ = 0.25 m and signed radial speed +5 m/s away from the source, the shift is −20 Hz. A moving receiver following a constant-distance circle does not have this direct-path radial shift, even though its speed is nonzero.

### 9.2.3 A direct ray and a reflected ray during motion

Each ray has its own path-length derivative and phase. As the receiver moves, the sum can strengthen or weaken even if the individual magnitudes scarcely change. For two received complex gains of unit amplitude, equal phase gives power 4, while opposite phase gives zero in the ideal model. The null is a consequence of coherent addition; it is not captured by summing the individual powers before detection.

### 9.2.4 Ground reflection as a two-ray reference

An ideal flat reflecting surface allows a second geometric path represented by the mirror location. Phase depends on both the path difference and the reflection coefficient. The exact cancellation of equal, opposite complex contributions is a useful limit, but real ground loss, antenna patterns, height uncertainty, and additional echoes change the result. Use the model when one direct and one ground-reflected contribution dominate the observation.

### 9.2.5 Slower attenuation from surroundings

A region behind an obstruction may show weaker local average power over dozens or hundreds of wavelengths. That is shadowing, in contrast to rapid changes from local phase addition. A 10 dB reduction in the local power mean leaves one tenth of the power. A measurement treating each fast sample as independent evidence about shadowing can understate uncertainty because samples in the same obstructed region share that condition.

### 9.2.6 More reflectors imply a collection of shifts and delays

When several rays arrive from different angles, each contributes a distinct delay and projected radial velocity. If two rays have Doppler shifts −20 and +30 Hz, their relative phase turns 50 cycles per second even though no ray is itself shifted by 50 Hz. This motivates a spread measure rather than only estimating a common frequency offset.

## 9.3 Writing an input/output law

A linear time-invariant approximation is appropriate only when the channel response is stationary enough over the relevant time window. A linear time-varying model still obeys superposition, but it can treat identical pulses differently depending on when they were launched.

### 9.3.1 Two clocks in a time-varying impulse response

Write y(t) = ∫h(t,τ)x(t−τ)dτ + z(t), where t is receive time and τ is elapsed delay. A tapped version is h(t,τ) = Σₖ aₖ(t)δ(τ−τₖ(t)). For fixed aₖ and τₖ this reduces to ordinary convolution. For fixed t the frequency function H(t,f) = ∫h(t,τ)exp(−j2πfτ)dτ describes how different frequencies contribute at that time, but is not a single global Fourier multiplier.

### 9.3.2 Doppler spread and the time scale of change

Motion creates a distribution of frequency shifts, whose spread sets the rough inverse time scale for gain correlation. If the occupied shift range spans 100 Hz, 10 ms is an order-of-magnitude correlation scale, not an exact threshold; the actual correlation function and its chosen cutoff matter. Compare this scale with observation and update intervals whenever reusing one channel estimate across multiple symbols.

### 9.3.3 Delay spread and the bandwidth of a flat approximation

Two echoes separated by Δτ accumulate relative phase 2πΔfΔτ across a frequency difference Δf. With Δτ = 2 μs, a frequency change of 250 kHz changes relative phase by π. A narrow band may see roughly one gain; a much broader one may experience strong variation across its frequencies. “Coherence bandwidth” is an inverse-delay-spread scale, with a numerical constant that depends on definition and the delay profile.

## 9.4 Keeping amplitude and phase at baseband

Represent the real passband waveform by its complex envelope relative to a reference carrier. A path delay contributes the envelope delay **and** a carrier phase factor exp(−j2πf꜀τ). Dropping the latter gives wrong addition across paths even when τ is too short to resolve in the envelope. In baseband, retain both quadratures when an unknown complex gain can rotate the signal.

### 9.4.1 From continuous paths to sampled channel taps

After pulse shaping, filtering and sampling, a model is y[k] = Σₗ h[k,l]x[k−l]+w[k]. A physical echo need not land exactly at an integer sample delay: its contribution is distributed by the combined transmit/receive pulse response. The discrete tap index is thus a coordinate of the effective sampled channel, not automatically the identity of one physical reflector.

## 9.5 Probability models of gain

Many weak contributions with varied phases motivate a circular Gaussian complex gain. Its magnitude is Rayleigh, and its squared magnitude is exponential. Adding a dominant approximately fixed complex contribution gives a Rician magnitude. These are modeling hypotheses; compare measurements with the assumed distribution and track whether a gain is shared over multiple symbols.

### 9.5.1 Noise scaling in passband and envelope coordinates

With complex envelope noise Z = Zᴵ + jZᑫ, the convention E|Z|²=N₀ means each real axis has variance N₀/2 in the circular model. Bandwidth and receive filtering determine a continuous-time noise process's power; a variance at a unit-energy projection is not automatically the same as variance of unfiltered time samples. Always state the convention before interpreting SNR.

## 9.6 Deciding with an uncertain channel

Condition on the known or estimated gain if it is available. If it is unknown, either model it and marginalize the likelihood or select a statistic invariant to the missing information. Losing knowledge of phase can change what signaling is distinguishable, not merely increase a constant in a noise term.

### 9.6.1 Coherent binary detection with a Rayleigh gain

For y=hx+z, equal-prior antipodal x=±√E and known h, the sign of Re{h* y} suffices. Conditional error is Q(√(2|h|²E/N₀)); compute average error by averaging over the random gain, not by inserting its mean power into Q. For normalized Rayleigh fading and average SNR 10, the resulting BPSK error is ½(1−√(10/11))≈0.0233. The AWGN calculation at fixed SNR 10 is far smaller because it excludes deep fades.

### 9.6.2 Known amplitude but no phase reference

For two alternatives carried on orthogonal dimensions with unknown uniformly random phase and a known amplitude, the sufficient magnitudes are those of the two complex correlator outputs. Under equal priors and common noise power, choose the larger energy. In contrast, ± on the same dimension with independent uniform unknown phase induce identical observation laws; taking absolute value cannot recover their sign.

### 9.6.3 A dominant component alters the magnitude average

In flat Rician fading, the gain magnitude distribution reflects both a dominant component and diffuse scattering. For an energy-based orthogonal detector, a conditional error given |h| can be averaged over the Rician magnitude. Increasing the dominant-to-diffuse power ratio at fixed mean received power generally reduces deep fades, but if the dominant phase is known the receiver can use it; an envelope-only calculation is then not a claim of optimality.

## 9.7 Getting a channel estimate and judging its age

Receiver-side estimates come from observations with a modeled relationship to the unknown channel. Separate training uncertainty from subsequent channel drift. A high-quality estimate of yesterday's channel tells little about an observation whose gain has changed today; the same reasoning applies at symbol and millisecond scales.

### 9.7.1 Known reference symbols and fit quality

In a benign simulated link with a constant complex gain, known references xₖ and received samples yₖ give least-squares ĥ=Σxₖ* yₖ/Σ|xₖ|². With independent equal-variance noise, estimate variance is N₀/Σ|xₖ|². Doubling total reference energy halves that conditional variance under the model. Reference fit quality alone does not validate extrapolation beyond the coherence interval.

### 9.7.2 Using resolved echoes rather than discarding them

A rake-style receiver correlates with appropriately delayed signal templates and combines resolved paths with weights accounting for phase and reliability. For independent equal-noise branches carrying the same symbol, combining with conjugate gains yields an SNR equal to the sum of branch SNRs. This simplification fails when templates or noise observations are strongly correlated.

## 9.8 Diversity reduces the cost of a single deep fade

Redundant observations across sufficiently independent times, frequencies, or receiver branches can make simultaneous weak gains less likely. If two independent branches each fall below a useful threshold with probability 0.1, the probability both do is 0.01; if they are perfectly correlated, it remains 0.1. Diversity is therefore a statement about joint statistics and combining, not just the count of copies.

## 9.9 A historical direct-sequence cellular example

Use IS-95 as a historical case study linking source rate, error-control redundancy, spreading, channel estimation, and power variation. Its historical design demonstrates choices made under specific bandwidth, handset, and voice-traffic constraints. It is not a specification for modern radio operation.

### 9.9.1 Compressing voice before adding channel redundancy

A voice coder can use a lower payload rate during intervals that need fewer bits to preserve intelligibility. This removes redundant source information before channel coding adds carefully chosen redundancy for reliable recovery. The two actions serve different purposes. A source-rate reduction should be judged against quality as well as the reclaimed channel budget.

### 9.9.2 Coding and spreading solve different problems

A channel code restricts valid bit sequences and makes combinations distinguishable despite noise. Spreading represents a symbol over a longer chip waveform to support correlation-based separation of signals. Count payload, coded symbols, and chips separately; a high chip rate is not the user's data rate.

### 9.9.3 Trellis decisions under changing reliability

A fading receiver can adjust branch metrics according to the estimated gain and noise, so a symbol near a fade is not treated as equally reliable as a strongly observed one. Under the ideal known-gain model the Euclidean branch term is |yₖ−hₖsₖ|²/N₀. If a gain estimate is uncertain, the plain coherent metric is an approximation; reliability calibration matters more than the mere presence of a trellis.

### 9.9.4 Separating the chip waveform and the decision statistic

The transmitter maps information-coded symbols to waveforms; the receiver builds timed correlation outputs before making data decisions. Perfect synchronization in a toy model helps isolate a detection effect, but real timing and phase uncertainty change the observations. Keep clear which quantities a simplified simulation assumes known and which it actually estimates.

### 9.9.5 Multiuser effects as a receiver-side capacity issue

Other users' signals are not necessarily orthogonal after propagation and timing differences. Their residual correlations affect the receiver's error rate, especially if powers differ greatly. A capacity prediction must account for the received-power distribution and load instead of relying solely on nominal sequence correlation. The focus is model validation and ordinary coexistence, not manipulation of other links.

## 9.10 Model-selection checklist for wireless receivers

Check, in order, how wide the signal is relative to frequency variation, how long the decision window is relative to time variation, what receiver information is actually available, and whether branches have independent fading. This sequence separates memory, drift, uncertainty, and diversity, which would otherwise all be explained away as “bad SNR.”

## 9.11 Averaging an energy detector's conditional errors

For equally likely orthogonal symbols in independent circular Gaussian noise with known signal magnitude A and uniform unknown phase, the noise-only correlator energy is exponential with mean N₀. If T is the observed energy on the signal branch, P(error|T)=exp(−T/N₀). Integrating over T=|A+Z|² gives ½exp(−A²/(2N₀)). For A²/N₀=4 this is about 0.0677. This calculation concerns two orthogonal correlators and does **not** apply to unknown-phase antipodal signaling on one correlator.

## 9.12 Original practice and answers

- **A fivefold wider waveform enters the same static room model. Can yesterday's single complex gain be enough?** Not necessarily. Widening frequency support increases phase variation across the band; if multiple echoes matter, fit an effective delayed channel instead.
- **Can two paths with the same total received power yield different decision reliability?** Yes. Their phase, delays, and correlation determine whether their contributions reinforce, cancel, smear a symbol, or provide diversity.
- **When does the best sign detector stop seeing the sign at all?** With symmetric antipodal signaling and an independent uniform unknown phase in a single symbol observation, the two likelihoods become identical. Additional phase information or a different signaling pair is required.
