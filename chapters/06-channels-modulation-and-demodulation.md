# 6. From data symbols to channel waveforms and back

The engineering problem is to transmit a sequence using a physically admissible waveform, then recover the symbols with a controlled amount of ambiguity. A clean separation of mapper, pulse shaper, channel, receive filter, sampler, and decision rule makes it possible to measure which part limits performance.

## 6.1 The communication chain

A symbol is an abstract label, not an electrical signal. A modulator maps labels to amplitudes and those amplitudes to a continuous waveform. A demodulator performs projections or measurements; a detector converts the resulting observations into decisions. Keep these last two steps distinct: the same front end can support a nearest-neighbor hard decision or provide reliability scores for a decoder.

## 6.2 Encoding information in pulse amplitudes

With symbol spacing T, PAM sends x(t) = Σₖ aₖp(t−kT). The pulse p is shared and the coefficient aₖ changes with the symbol. Overlap in time is normally acceptable. The key is whether a receiver can separate coefficients at its chosen measurement times, not whether plotted pulses overlap.

### 6.2.1 Designing the alphabet

A real four-point alphabet {−3a, −a, a, 3a} conveys two bits per uncoded symbol. Equally likely symbols give average coordinate energy 5a² and minimum separation 2a. For a unit-energy basis pulse and average energy 20, take a = 2 and get separation 4. The same energy spread across more points shrinks spacing. This explains why adding points can raise bits per symbol while requiring better channel quality.

### 6.2.2 Determining what the channel changes

A linear time-invariant channel with impulse response h replaces each p by p ∗ h. A later receive filter q produces composite pulse g = p ∗ h ∗ q. At sampling times, tap values g(mT) tell you how much information leaks from other symbols. For example, with g(0)=1 and only g(T)=0.25 among other taps, samples become yₖ=aₖ+0.25aₖ₋₁ before noise. A single waveform model can thus distinguish deterministic memory from random additive uncertainty.

### 6.2.3 Choosing a transmitted pulse

A rectangular pulse is simple and localized but has spectral sidelobes; an ideal sinc reaches the smallest Nyquist bandwidth but is infinite in time and decays slowly. Excess bandwidth buys a smoother frequency transition and can make finite filters and timing more practical. A normalized raised-cosine composite pulse with roll-off α occupies |f|≤(1+α)/(2T). With T=10 μs and α=0.4 this is 70 kHz in either direction from baseband zero.

### 6.2.4 Extracting amplitude observations

Filter or correlate with a reference pulse and sample at the symbol timing; divide by a known gain if needed. In white noise a matched filter maximizes the sample SNR for a single known pulse shape. That alone does not guarantee absence of ISI for an arbitrary pulse train. For normalized orthogonal pulses and a flat channel it gives observations aₖ+nₖ; alphabet boundaries, priors and the noise law then determine a decision.

## 6.3 A sampling condition for no intersymbol interference

For a composite pulse g with target gain one, set g(0)=1 and g(mT)=0 for every nonzero integer m. In frequency, under the usual regularity assumptions, the equivalent test is Σₗ G(f−l/T)=T. Derive it by taking Fourier-series coefficients of that periodic sum: they are proportional to g(mT). Use this check on the composite response, not just the transmitter.

### 6.3.1 Complementary transitions at the band edge

Where two adjacent spectral replicas overlap around f=1/(2T), one may taper down exactly as the other rises. This keeps the sum flat. A raised-cosine transition does this with a smooth slope; independently choosing two unrelated tapers usually fails. For α=0.5, the transition in positive baseband frequencies spans 0.25/T to 0.75/T, with value T/2 at its midpoint.

### 6.3.2 Making shifted transmit pulses orthonormal

For transmit pulse p, the inner product of p(t) with p(t−mT) is its autocorrelation at mT. The Fourier transform of this autocorrelation is |P(f)|², so the criterion now applies to shifted replicas of |P|². A square-root raised-cosine transmit amplitude response and its matched receive filter combine to a raised-cosine spectrum in a flat channel. Placing a full raised cosine at both ends does not generally give the desired composite spectrum.

### 6.3.3 Reversing the source-sampling viewpoint

An expansion in orthonormal shifts supports both analysis (take waveform coordinates, then encode them) and synthesis (start with symbol coordinates, then build a waveform). In noiseless orthonormal synthesis, sequence energy equals waveform energy. Source coding chooses which coordinates can be approximated or omitted; modulation chooses which coordinates a channel can convey with manageable distortion.

## 6.4 Moving a signal between frequency bands

Multiplication by a sinusoid translates spectra to neighborhoods of ±f꜀. A real passband waveform has conjugate-symmetric positive and negative frequency parts. A coherent receiver translates the desired band to zero frequency and filters away the other terms. Use this representation when the channel carries a band away from zero rather than low frequencies directly.

### 6.4.1 A real envelope on one carrier

Let s(t)=m(t)cos(2πf꜀t), with m bandlimited to |f|≤B and f꜀>B. Its spectrum is [M(f−f꜀)+M(f+f꜀)]/2. Multiplying by 2cos(2πf꜀t) gives m(t) plus an image at twice the carrier, which low-pass filtering removes. A phase error θ multiplies the recovered amplitude by cos θ; at 60° it halves it. Receiver carrier alignment therefore changes measurement quality even without additive noise.

## 6.5 Using both quadratures

Complex baseband z=I+jQ is a convenient record of two real degrees of freedom. Our convention is s(t)=Re{z(t)eʲ²πᶠᶜᵗ}=I(t)cos(2πf꜀t)−Q(t)sin(2πf꜀t). Keep this sign convention consistent at both ends. The complex baseband model is bookkeeping, not a complex-valued voltage.

### 6.5.1 Choosing points in a plane

Square 16-QAM uses four amplitudes on each axis and carries four uncoded bits per symbol. If each coordinate is one of {−3a,−a,a,3a}, E|z|²=10a² and nearest-neighbor distance is 2a. For average coordinate-pair energy 1, a=1/√10 and distance ≈0.632. Labeling adjacent points with one-bit differences can reduce bit cost for typical nearest-neighbor errors without changing distances.

### 6.5.2 Building and recovering the envelope

Pulse-shape I and Q using a common real pulse; equivalently form Σₖ zₖp(t−kT). A matched filter and correct sampler give complex observations. With an undistorted square grid and circular Gaussian noise, minimizing squared Euclidean distance splits into two scalar nearest-level decisions. For example, observation −2.2a+0.7ja maps to −3a+ja. Colored or correlated noise may call for a different metric.

### 6.5.3 Mapping the two branches through passband

Under the chosen convention, multiply the received waveform by 2cos for I and −2sin for Q before filtering. The low-pass portions recover each branch, while the high-frequency terms are rejected. A factor √2 is often included in the transmit convention to conserve energy between real passband and complex baseband; a receiver must use the matching scale. If the complex envelope is limited to −B…B, its positive-frequency passband span is 2B, not B.

### 6.5.4 Implementation checks that matter

In a digital implementation, the map followed by interpolation/filtering makes the envelope; receiver filtering and decimation recover regularly spaced observations. Inspect Q sign, sample delay, filter transients, clipping and I/Q gain mismatch separately. For a noiseless four-point test, the output should reproduce all four quadrants with the same gain. A conjugated constellation points to sign or frequency-convention trouble rather than a weaker channel.

## 6.6 Counting waveform coordinates

A real low-pass waveform with bandwidth B and observation duration L has roughly 2BL real degrees of freedom, with edge conventions and finite-time approximations made explicit. QAM supplies two real coordinates each complex symbol interval. Counting real axes instead of labels prevents treating quadrature as a free doubling of degrees of freedom at fixed passband bandwidth.

### 6.6.1 Translating geometric distance into waveform distance

For orthonormal pulse coordinates, squared signal distance is Σₖ|aₖ−bₖ|²; cross terms vanish. If two unit-energy real pulses have inner product 0.3, the difference waveform p₁−p₂ instead has energy 1+1−2(0.3)=1.4, not 2. In a nonorthogonal expansion use the Gram matrix, or first project onto an orthonormal basis, so a detector sees the right geometry.

## 6.7 Aligning the receive carrier

A residual phase produces a rotation; a residual frequency error makes the phase grow over time. Both mix I with Q. With a known pilot symbol, complex multiplication by its conjugate produces a phase reference. A receiver can also use trusted decisions after acquisition, but wrong decisions can contaminate that reference.

### 6.7.1 Following small phase changes despite noise

Average pilot correlations before extracting their argument if the phase changes slowly across the window. This suppresses independent noise; increasing the window too far smears genuine drift. For unit pilots with observed complex correlations 1+j0.1 and 1+j0.3, their summed phase is atan(0.2) ≈ 11.3°. Verify the phase-corrected constellation rather than relying solely on a single noisy pilot.

### 6.7.2 Recognizing failure beyond the tracking range

For square QAM, rotation by 90° preserves the point set but often changes labels. A blind estimator can lock to an indistinguishable orientation or slip between orientations. Known training labels, framing checks, or suitable differential schemes resolve that ambiguity. Use acquisition checks for large initial error rather than assuming a fine-tracking method will acquire from an arbitrary rotation.

## 6.8 Putting the transmitter and receiver together

The mapper and unit conventions determine the geometry; the composite pulse and timing determine ISI; carrier recovery aligns axes; noise and priors govern decisions. A useful debugging order is noiseless single symbol, noiseless sequence, calibrated offsets, then random noise. Each stage tests a narrower mechanism than a final bit-error number alone.

## 6.9 Practice: from an eye opening to a decision

**Q.** A binary PAM system has aₖ∈{−1,+1}, g(0)=1 and g(T)=0.25, with no other taps. What is the smallest absolute noiseless sample? **A.** 0.75. The preceding bit can oppose the current bit but cannot reverse its sign in this model. A zero threshold still works noiselessly; the worst margin has shrunk by one quarter.

**Q.** At T=5 μs with α=0.2, what is the occupied positive-frequency width after QAM translation? **A.** The envelope extends to ±120 kHz, hence the width around the positive carrier is 240 kHz.
