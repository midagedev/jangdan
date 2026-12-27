# What is proved, and what isn't

The engine is written so that the same source compiles with `rustc` and with Rattle, whose prover checks code against written contracts. Two files are proved: [`src/harmony.rs`](../src/harmony.rs) and [`src/rhythm.rs`](../src/rhythm.rs). The contracts are in [`proof/contracts`](../proof/contracts).

Under those contracts, every function in the two files terminates without a panic, and:

| Function | Guarantee |
|---|---|
| `clashes` | Finds every pair of notes that sound together for at least the given time a minor second or minor ninth apart, and reports no other pair |
| `stack` | The note names are exactly the chord's, in the order of the inversion, and each note is within an octave above the one before |
| `voicing` | The same, and if any candidate has no two notes a semitone apart, the result has none either |
| `starts` | A bar is filled exactly, without gaps or overlaps. If it refuses, the lengths cannot fill the bar |
| `euclid` | The number of hits is right, and any stretch of the pattern is within one hit of a perfectly even spread |
| `swing` | Notes on the beat stay; only the off 16ths are delayed, by the given amount |

`proof/proofs/Stacking.antt` also proves, among other things, that transposing doesn't change which notes clash.

## Not proved

- That a song is good. No clashes is not the same as good.
- The composers (`src/make.rs`, `src/make/`). Tests check, for many seeds of each genre, that the check finds nothing to fix.
- That `voicing` picks the arrangement that moves least.
- Checks for notes outside the chord, ranges and bass (`lint.rs`), reading a score, the arpeggiator, the synths and voice, the effects and the mixer. These have tests only. That they call the proved functions within their contracts is also only tested.
- What the proof trusts: Rattle's prover, its contracts for the standard library, and that `rustc` gives the same source the same meaning.

`bash tools/prove.sh` runs the proof, and `bash tools/refuse.sh` checks that the prover rejects code that was broken on purpose. Both need a Rattle toolchain in `RATTLE_HOME`.
