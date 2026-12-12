# 1. Designing around a digital interface

Digital communication uses a discrete representation to cross a physical channel. That is a useful engineering boundary, not a claim that antennas, wire voltages, or sampling clocks are discrete. Consider an equipment monitor that reports exact alarm states and approximate vibration levels: the first needs lossless representation, the second an explicit amplitude error budget. Both still travel as waveforms.

## 1.1 Choosing interfaces and placing responsibilities

A layered design gives each subsystem a contract: e.g., the compressor emits byte strings, a packetizer marks their boundaries, and the link reports accepted frames or erasures. Specify units, order, reliability and failure semantics. An interface described as “20 Mb/s” remains ambiguous without the distinction between raw coded bits and delivered payload. Standardize the contract when implementations need to interoperate or evolve independently; revisit the partitions when buffering, delay, or energy makes the global optimum depend on interactions across layers.

## 1.2 Identifying what the source produces

A message sequence can already be discrete, such as machine-state labels, or originate as a physical waveform to be sampled and quantized. Ask what must be recovered and what distortions matter. Source statistics are a modeling assumption: an average alarm rate from a production line does not imply independent alarm events. Before choosing a representation, check whether a burst signals a real regime shift.

### 1.2.1 Representing source information economically

Source encoding removes predictable structure; lossy encoding also discards detail under a distortion criterion. If four equiprobable labels occur, two bits per label are already optimal for symbolwise binary prefix coding. If one label occurs 7/8 of the time, a short codeword for that label reduces the mean length but yields a variable output rate. Buffers, framing, and latency constraints still matter. Do not use a lossy code for an identifier merely because approximate readings in the same packet permit one.

## 1.3 Reasoning about the physical path

A channel may limit bandwidth and power, add noise, produce delayed echoes, or vary in time. Choose a model that preserves the dominant impairment: additive noise for a stable link when echoes are already equalized, or a channel with memory when adjacent symbols blur. A symbol error is a decision error in the selected signaling alphabet; the number of bit errors it causes depends on the mapping. An erasure says no decision was accepted and is not the same outcome.

### 1.3.1 Mapping symbols to signals

Modulation chooses signal alternatives so a receiver can distinguish them under the channel model. Four distinguishable alternatives label two ordinary bits per symbol, but that count is not a reliability guarantee; increasing order at fixed average power can bring signal points closer together. Pulse shape, timing, and packet overhead determine the relationship between symbol rate, bandwidth, and useful rate.

### 1.3.2 Buying reliability with redundancy

Channel coding adds constrained redundancy: among all length-n sequences, only a subset represent messages. The decoder can use those constraints, and reliability information about received symbols, to distinguish competing messages. For a 3-repeat binary code on independent bit flips of probability p, majority decoding fails with 3p²(1−p)+p³. At p=0.01 this is 0.000298 rather than 0.01, but three transmitted bits carry one message bit. A common outage that flips all three repetitions together defeats the independence gain.

## 1.4 Defining the handoff between the source and the link

An agreed digital handoff makes “rate” measurable and separates acceptable source distortion from link delivery errors. A lossless compressor, a forward error-correcting code, and a modulator solve different problems in sequence: the first exploits predictability, the second introduces structured predictability, and the last produces a physical signal. Compression does not correct errors, and adding parity does not recover detail that was intentionally quantized away.

### 1.4.1 When the interface belongs to a network

Once nodes share resources, a fixed immediate bit pipe is not always an adequate service model. Packets incur queueing, frame headers consume capacity, and congestion may cause delays or drops. Suppose 200-byte payloads have 20 bytes of overhead and the link code has rate 3/4. At 2 million modulation-input coded bits/s, perfect delivery caps payload throughput at 2 million × (3/4) × (200/220) ≈ 1.36 Mb/s before idle periods and retransmissions. Which layer should report a deadline violation? The one responsible for the application service contract, even if the underlying cause is a queue elsewhere.

## 1.5 A route through the prerequisites

Learn the distinction between compressing and protecting bits first, then follow a signal from a discrete symbol through its waveform representation and into a noisy decision. Read the original chapter's references for historical and technical context; to practice now, take a simple telemetry path and annotate each boundary with input units, output units, and an error mode.

**Q.** Moving from uncoded binary signaling to coded four-level signaling doubles label bits per symbol. Does payload rate double?  
**A.** Not necessarily. At unchanged symbol rate, a rate-1/2 code exactly spends the added label bits on redundancy, before framing and protocol changes.

**Q.** A compressor produces bursty output. Must the link vary its physical bit rate?  
**A.** No. A buffer can absorb short bursts at fixed bit rate, but its depth and latency must fit the traffic envelope.
