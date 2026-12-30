<div align="center">

# Jangdan

**The procedural synth-music generator for agents.**

One number becomes a finished song. Your agent edits it as text.<br>
You listen, and say what to change.

[![The demo: five towers twist, stop one by one, and light the city](docs/media/play.webp)](https://jangdan.midagedev.com/)

### [▶ Hear what it makes: press play in the web demo](https://jangdan.midagedev.com/)

[한국어](README.ko.md)

</div>

---

Synthesizers have knobs because people have hands. Agents have text.

Jangdan is a whole studio that an agent can operate. It composes procedurally, from a genre and a seed: harmony, groove, melody, arrangement, sound and mix. Then it plays the result on its own synths, all behind one small command and one plain text file.

**No samples. No audio model. No plug-ins. No network.** Just music theory, oscillators and dice.

Paste this into Claude Code, Codex, or anything that can run a command and edit a file:

```text
Set up Jangdan from https://github.com/midagedev/jangdan (follow skills/jangdan/SKILL.md),
then make me a 90-second lofi track for a rainy coding video.
```

And then just talk:

> *Keep the melody, but make the chords sadder.*<br>
> *Take the drums out for two bars before the hook.*<br>
> *Sweep the filter into the drop, and bring it back smoothly.*<br>
> *Make it exactly 30 seconds, and land the drop at 8, when the product appears.*<br>
> *Give me the bass on its own, and a MIDI file.*

## Why an agent can play it

**The song is text.** It reads like a score, diffs like code, and lives in git.

```text
title Winter Bus Stop
tempo 82

[2-tune 4]
chords: Bmaj9 | Bm6 | Bbm7 | Ebm9
kick:   x......x..x..... | % | % | x......x..x....o
lead:   C#5:6! C#5:2? Eb5:2~ C#5:6! | Ab4:3! Ab4:3 Ab4:6! -:4 | ...
lead.lp: 800 17000
```

**It never starts from a blank page.** `jd make lofi 9` writes a finished song: sixteen genres, each with its own rules for harmony, groove, hooks, arrangement and mix. Then the agent changes only what you asked for. A new tune over the same drums is one number.

**It cuts to the picture.** One line makes the song end on the second and drop on the second. Add `bed` and the tune steps aside for a voice.

```console
$ jd make electronica 7 song.jd && jd fit song.jd film.jd 30 drop=8
drops at 8.00 s, ends at 30.00 s, 120.0 BPM (was 121.0)
```

**It can check its own work.** An agent can't hear, so the engine tells it what it would have heard: which notes clash and in which bar, which part is buried, which chords would fit under the tune you want to keep.

```console
$ jd chords song.jd Ebmaj9 song,twin
bright    swap Ebmaj9: Ebadd9 keep song twin           fits
wistful   swap Ebmaj9: Cm7 keep song twin              fits
tense     swap Ebmaj9: A7 keep song twin               4 clashes
```

**The same input gives the same song.** On a Mac, on a Linux box and in the browser, letter for letter. An edit changes what it says, and nothing else.

## The demo

[**jangdan.midagedev.com**](https://jangdan.midagedev.com/) is the engine as a slot machine. Five towers stand for Beat, Chords, Melody, Sound and Story. Press the button: a new song gets written, the city goes dark, the floors twist, and as each tower locks you hear its part come in. The lit windows are the actual notes, and the fireworks follow the melody.

It has one big button and no knobs, on purpose. For the knobs, open [**the studio**](https://jangdan.midagedev.com/disc/): pick a genre and a whole song is written, the notes fall onto a keyboard and drum pads you can play, and every track has a synth, an envelope, a filter, effects and a scope. Lock the parts you like and generate the rest again.

When you like what you hear, **Download** saves it as a WAV, free for any use, and **Remix in Claude Code** hands that exact song to your agent.

## Install

One file, about 2 MB, for macOS, Linux and Windows:

```sh
curl -fsSL https://raw.githubusercontent.com/midagedev/jangdan/main/skills/jangdan/scripts/get.sh | sh
```

To keep the skill, copy [`skills/jangdan`](skills/jangdan) into `~/.claude/skills/`. With Rust, `cargo install --git https://github.com/midagedev/jangdan` builds the same program; it has no dependencies.

| Command | |
|---|---|
| `jd make GENRE SEED out.jd` | Write a song: electronica, twostep, house, techno, synthwave, futurebass, dubstep, trance, vocaloid, chiptune, dnb, trap, lofi, ambient, aria, vesper |
| `jd again in.jd out.jd melody=7` | Rewrite one branch: harmony, rhythm, melody, form, sound or direct |
| `jd show song.jd` | The map: sections, bars, chords, who plays where |
| `jd chords song.jd CHORD [parts]` | Chords that could replace this one |
| `jd check song.jd` | Clashing notes and loudness, part by part |
| `jd render song.jd out.wav [parts]` | The finished song, or single parts |
| `jd midi song.jd out.mid [parts]` | MIDI for your DAW |
| `jd patches` | Every sound and setting |

The full language is in [score.md](skills/jangdan/references/score.md).

## Inside

- **Sound.** Analog-style oscillators, FM, wavetables, hard sync, a humming formant voice, synthesised drums, reverbs, delays, tape, sidechain, multiband compression and a limiter. One Rust crate, no dependencies. In the browser it is a 500 KB download in an AudioWorklet.
- **Proof.** The functions that find clashing notes, voice chords, fill bars, spread rhythms and apply swing are formally verified under stated conditions. [What is proved, and what isn't](docs/proof.md). Whether a song is *good* can't be proved. That part is yours.

## What it can't do

- Sing words. The voice hums and goes *la*.
- Sound like a live band. It is a room full of synths.
- Listen. Your agent can measure a song, but you are the one with ears.

## In this repository

| | |
|---|---|
| [`src/`](src) | The engine and the `jd` program |
| [`skills/jangdan/`](skills/jangdan) | The skill for your agent, and the score language |
| [`web/`](web) | The demo and the studio |
| [`proof/`](proof) | Contracts and proofs for the music theory |

*Jangdan* (장단) is the Korean word for the rhythmic cycles that hold a piece of music together.

## License

**The music you make is free to use for anything, paid work included, with no credit needed** ([CC0](MUSIC-LICENSE.md)). The same seed gives everyone the same song, so it isn't exclusive.

The code is [MIT](LICENSE). The name, characters and artwork have their own terms in [`ASSETS-LICENSE`](ASSETS-LICENSE).
