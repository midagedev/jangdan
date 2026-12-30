# The .jd score language

A file has three parts in this order: the header, the sections, and lines that work on the finished song.

## Header

| Line | Meaning |
|---|---|
| `title NAME`, `tempo 172`, `loudness -14` | Name, BPM, target loudness (LUFS) |
| `swing 58` | Delays every second 16th (50 straight to 75) |
| `space 3`, `plate 1.8`, `echo 3` | Reverb length (s), plate length (s, for `plt=`), delay time in 16ths (for `dly=`) |
| `tape 0.5`, `vinyl 0.5`, `life 0.5`, `room 0.3` | Tape wobble, vinyl noise, small per-note differences, a shared small room (0 to 1) |
| `drums 0.6`, `punch 0.5`, `crack 0.4` | Parallel drum compression, drum attack, how much snare and clap push others aside |
| `pump 0.8`, `dip 3.6` | How strongly the kick ducks the reverbs, and for how many 16ths a kick ducks other parts. Without either, `duck=` does almost nothing |
| `clip 2`, `multi 0.5` | Peak clipping before the limiter (dB), multiband compression |
| `tone 1 -2 0 1.5 2` | Master EQ in dB: below 100, 230, 800, 3100, above 6500 Hz |
| `mono 130`, `wide 0.4` | Mono below this (Hz), wider highs |
| `inst lead: grand cut=6000 gain=-3` | A part: sound, then settings. `jd patches` lists both |
| `layer spark of lead: bell oct=1` | Doubles a part with another sound |
| `lfo bass: res 0.1 0.8 sine 16` | Moves a setting: low, high, shape (`sine tri up down square rand`), 16ths per cycle |
| `arp keys: updown 1 2 x.xx` | Plays chords one note at a time: order (`up down updown rand`), 16ths per note, octaves, rhythm |
| `gator wall: x.x. xxx. x` | Opens and closes low, mid and high bands in their own rhythms |

## Sections

`[verse 2]` starts a section of 2 bars. Optional: `play verse verse` sets the order.

| Line | Meaning |
|---|---|
| `chords: Gmaj7 \| A7:8 F#7:8` | Lengths in 16ths; none means one bar |
| `lead: D5:4 -:2 F#5:2! A5:8 \| %` | note:length; each bar adds up to 16; `-` rests; `%` repeats the bar before |
| `keys: *:4 -:4 *:8` | `*` is the current chord; `^1 ^2` its first, second note |
| `bass: _:12 _+:4` | `_` is the chord's bass note; `+` and `-` shift by an octave |
| `kick: x...x...x..ox...` | Drums, one character per 16th: `X` loud, `x` normal, `o` soft, `.` rest, `2` to `9` a roll in that step |
| `perc: E(5,16) \| E(3,8,1)` | Euclidean rhythm: 5 hits in 16 steps; the third number rotates it |
| `keys.lp: 300 800 \| 6000! \| -` | A knob turned by hand. Points are spread over the bar and glide; `!` holds until the next point; `-` leaves the bar empty |
| `kick+bass.vol: 0 \| 0! 0! 0! -60!` | Several parts at once |
| `mix.lp: 17000 900 \| 300` | The whole song: `lp hp res vol`, `rep` (repeat the last slice), `stop` (tape stop) |

After a length: `!` loud, `?` soft, `~` tie (same note) or slide (other note).
The bowed sounds `violin violins cello` change bow on every note; with `~` the next note stays in the same bow. `piano` is a struck string and rings on; `hush` is the same with felt on the hammers.

`soprano` sings without words and `sopranos` are a choir of them. `ah=` opens the mouth from *oo* (0) through *oh* (0.5) to *ah* (1), and `C5:4=u`, `=o` or `=a` does it for one note. `heroine` sings syllables like `idol`, but as clearly as a voice actor (`act=1`). `guitar` is a distorted electric (play roots and fifths; `amp=` sets the distortion), `jangle` a clean one, and `picked` a bass played with a pick.
`F1:8@6` opens and closes the filter six times in 8 steps (a wobble; depth is the sound's `wdep`). `F1:4x8` splits 4 steps into 8 hits.
`C5:4=ra` sings "ra" with the voice sound `idol`; `=음` hums.
Fractions such as `4/3` work as lengths. A bar with only `-` rests. A line that starts with `|` continues the line before. `# ` starts a comment.

## Lines at the end

| Line | Meaning |
|---|---|
| `swap Dm7: G9sus4` | Changes that chord everywhere and moves the notes along |
| `swap Dm7: Dm9 keep song twin` | The same, but the named parts keep every note and the others make room |
| `voice lead: violin gain=-5` | Gives that part another sound; its notes stay, its layers go silent. Kept when you rewrite the tune, chords or beat |
| `swap 5.1: E7` | Only the chord at bar 5, step 1 |
| `edit lead: 5.3=E4:2@0.8 5.7=-C4` | Adds a note at bar 5, step 3 (2 long, strength 0.8); removes C4 at step 7. `5.3+17` is 17 ticks later |
| `edit kick: 5.3=x@0.8 5.7=-` | The same for drums |
| `fit 30 drop=8 bed` | Plays the finished song as a cut of 30 seconds that drops at 8 seconds. `drop=` is optional; `fit 48 drop=10,24` drops several times and the last is the big one. `bed` leaves the tune out and turns the song down to -18 LUFS; `fit bed` does only that. Runs last, wherever it stands |

They run in the order in which they are written.
