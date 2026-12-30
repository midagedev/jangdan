---
name: jangdan
description: Make and edit synth music with the Jangdan engine. Use when the user wants a song, a beat or background music for a product video, a demo or a presentation (warm electronica, two-step, house, lofi, synthwave, future bass, dubstep, trance, vocaloid-style, chiptune, drum & bass, trap, techno, ambient, violin over running house, wordless soprano and choir over strings), pastes a song line from the Jangdan city page, or asks to change the melody, chords, drums, sounds, arrangement or mix of a .jd file.
---

# Jangdan

Jangdan turns a genre and a seed number into a full song, using only synthesis: no samples, no AI model, no network.
A song is one plain text file (`.jd`). You edit the text, check it, and render it to WAV.

The same genre and seeds always give the same song, so a line such as `house 5 melody=9` *is* the song.

## Set up (once)

One file, nothing else to install. The script picks the build for this computer (macOS, Linux, Windows with Git Bash), checks its checksum and prints where it put it:

```sh
sh <this skill's folder>/scripts/get.sh            # the newest version
sh <this skill's folder>/scripts/get.sh 0.6.0      # the version that a song line names
```

Without a local copy of this skill:

```sh
curl -fsSL https://raw.githubusercontent.com/midagedev/jangdan/main/skills/jangdan/scripts/get.sh | sh -s -- 0.6.0
```

Below, `jd` means the printed path; it is not on the PATH, so write it out in every command. No build for this computer? With `git` and `cargo`: clone https://github.com/midagedev/jangdan and run `cargo build --release`.

## Open a song from the web page

The page gives a genre, a seed, branch seeds if they differ, and the engine version. Use that version: a newer engine may write a different song from the same numbers. Pass the rest on as it is:

```sh
jd make house 4123 song.jd harmony=88 melody=9
jd render song.jd song.wav
```

Making a song takes a second or two. If you may play sound here, play the WAV for the user (`afplay` on macOS, `aplay` or `ffplay -nodisp -autoexit` on Linux, `start` on Windows); otherwise give them the path. Then ask what they would change.

Run `jd show song.jd` before the first edit. It lists the sections with their bar numbers, the chords, and every part with the sections it plays in.

## Commands

| Command | What it does |
|---|---|
| `jd make GENRE SEED out.jd [BRANCH=SEED ...]` | Write a song |
| `jd again in.jd out.jd BRANCH=SEED ...` | Rewrite only those branches; the rest and all edits stay |
| `jd fit in.jd out.jd SECONDS [drop=SECONDS[,SECONDS]] [bed]` | Cut or stretch the song to a video: it ends on that second and drops on that second. Several drops, `drop=10,24`: the last is the big one. `bed` takes the tune out and turns it down, for under a voice |
| `jd show song.jd` | Sections with bar numbers, chords, and where each part plays |
| `jd chords song.jd CHORD [part,part]` | Chords that could replace CHORD, by mood, as ready `swap` lines; tells which clash with the parts you keep |
| `jd check song.jd` | Report on harmony and levels. `고칠 것 N` (to fix) must be 0, else the exit code is 1. `살펴볼 것` (to look at) are hints; a generated song has some already |
| `jd render song.jd out.wav [part,part]` | Render everything, or only the named parts |
| `jd midi song.jd out.mid [part,part]` | Export MIDI for a DAW |
| `jd levels song.jd` | Loudness of each part before the master |
| `jd patches` | List all sounds and settings |

Genres: `electronica twostep house techno synthwave futurebass dubstep trance vocaloid chiptune dnb trap lofi ambient aria vesper`.

Reports and error messages are partly in Korean. Read them yourself and tell the user the result in their language.

## Which branch changes what

| The user says | Do this |
|---|---|
| "Another tune" | `melody=` a new number |
| "Different drums" | `rhythm=` |
| "Different sounds" | `sound=`, the notes stay |
| "Different build-up, drops elsewhere" | `form=`, and `direct=` for the filter moves and transitions |
| "Different chords" but keep the tune | `swap` lines that end in `keep` and the tune's parts (below). `harmony=` changes the key and rewrites the tune too |
| "A different song" | A new seed |

When you look for something better, make three or four candidates, render them, and let the user choose by ear. You cannot hear them. Say so, and never claim that one sounds better.

## The text

```text
title Midnight Rain
tempo 122
inst  lead: grand cut=4200 drive=0.12 gain=-2.2     a sound and its settings
inst  kick: bang drive=0.3 gain=-2.1

[hook 4]                                            a section and its length in bars
chords: Am7 | % | Dm7 | G7:8 E7:8                   lengths in 16ths; none = one bar; % = repeat the bar before
lead: -:3 A4:3 A4:2? C5:2 -:2 B4:2 -:2 | %          note:length, every bar adds up to 16. ! loud, ? soft, ~ tie or slide
keys: *:4 -:4 *:8 | %                               * = the current chord, _ = its bass note
kick: X...X...X...X... | %                          one character per 16th: X loud, x normal, o soft, . rest
lead.lp: 800 17000                                  a knob turned by hand over the bar (lp hp res vol ...)
mix.lp: 17000 900 | 400 17000!                      the same for the whole song
```

The full language is in [references/score.md](references/score.md) (raw: https://raw.githubusercontent.com/midagedev/jangdan/main/skills/jangdan/references/score.md). Read it before you write anything that is not shown here.

Two kinds of line go at the end of the file and work on the finished song, so they survive `jd again`:

```text
swap Dm7: G9sus4                 change that chord everywhere; the notes of all parts move along, the tune's too
swap Dm7: Dm9 keep song twin     the same, but these parts stay as they are and the others make room
swap 5.1: E7                     only at bar 5, step 1
edit lead: 5.3=E4:2@0.8 5.7=-C4  put a note at bar 5, step 3 (length 2, strength 0.8); remove C4 at step 7
edit kick: 5.3=x@0.8 5.7=-       the same for drums
```

## Names and places

- Part names differ from song to song: the tune may be `song`, `lead`, `voice` or something else, often with a second voice (`twin`) and an answer (`reply`). `jd show` tells you. A `layer` follows its part by itself.
- Bars are counted from 1 through the finished song. `[5-hook 4]` starts at the bar that `jd show` prints.
- `%` repeats the bar before it. Before you change one bar inside a section, write out the `%` that follow it, or they change too.
- Changing a `chords:` line by hand moves only `*` and `_`. Written notes stay, so prefer `swap`.

## Music for a video or a presentation

1. Ask, or work out from the edit: how long it is, at which second the big moment comes (the product appears, the title lands), and whether somebody talks over it.
2. Pick the genre by the picture. `electronica`: warm and confident, for product films and launches. `twostep`: dark, slow and restrained, for a serious or late-night mood. `lofi`: a calm bed for tutorials. `ambient`: slides with a lot of talk. `aria`: a violin sings over a running beat and leaps an octave up at the climax, for games, travel and stories. `vesper`: a wordless soprano with choir, harp and strings under a night sky, no house beat, for fantasy, endings and wonder. `house`, `futurebass`: fast and bright.
3. Make three candidates with different seeds, fit each one, and let the user choose:

```sh
jd make electronica 7 song.jd
jd fit song.jd film.jd 30 drop=8        # drops at 8.00 s, ends at 30.00 s
jd fit song.jd film.jd 48 drop=10,24    # a small drop at 10 s, the big one at 24 s
jd fit song.jd talk.jd 90 bed           # no tune, -18 LUFS, to lie under a voice
jd render film.jd film.wav
```

`fit` writes one line at the end of the file (`fit 30 drop=8`) and leaves the whole song in place: delete the line to get it back. Make other edits as usual, before or after. `jd show film.jd` prints the bars that are left, and the tempo it settled on; a bar lasts 240 / tempo seconds, so cut the picture on those. The drop always falls on the first beat of a bar and the tempo moves by 10 % at most: if a second can't be reached, `jd` names the nearest that can. Short edits work best with the drop at a quarter to a third of the length.

From about 40 seconds up, give it two or three drops, on the cuts that matter: one drop leaves a long quiet half and a long loud half. With several, the music pulls back and returns between them, holds its breath for the last beat before each, and comes back once more near the end. The last drop lands on its second exactly; the earlier ones land on the nearest bar, within 0.25 s, and `jd fit` prints where. Put them at least 3 seconds apart.

## Common requests

**Sadder chords, same tune.** `jd chords song.jd Ebmaj9 song,twin`, then append one of the `wistful` lines that says `fits`. Do this for one or two chords, not for all.

**No drums for two bars before the hook.** In the section before it, put `-` in those bars for every part that `jd show` calls `drum`. Keep the riser or fill if it leads into the hook.

**Filter sweep into the hook.** In the section before it, one group of points for each bar: `mix.lp: 17000 6000 | 2500 900 | 500 450 600 900 | 1500 3000 7000 17000`. It ends open, so the downbeat lands clear. Look first whether the section has a `mix.lp` already.

**Only one instrument.** `jd render song.jd bass.wav bass`. The file is as long as the song.

## How to edit

1. Copy the file before a bigger change, so that the user can go back.
2. Change one thing at a time. Two changes at once, and nobody knows which one helped.
3. Run `jd check` and fix what it asks for. It can't tell that a part changed by accident; compare `jd midi` output of that part for that. It finds clashing notes and parts that are too loud or buried; it does not know whether the song is good.
4. Render, play, and ask.

Some habits that the generator follows, worth keeping when you edit by hand:

- Keep the first beat clear after a filter sweep: let it rise smoothly *into* the downbeat instead of snapping open.
- In dance music the kick marks all four beats; put syncopation in the bass and chords, not in the kick.
- Leave gaps in the melody. Repeat a short idea and change its end.
- A part with `gain` far above its neighbours usually needs a lower `cut`, or fewer notes at the same time, not more volume.

## Finish

Give the user the WAV and the `.jd`. For video, `ffmpeg -i film.mp4 -i song.wav -map 0:v -map 1:a -c:v copy -shortest out.mp4`.
The engine is MIT-licensed. The music you make is free to use for anything, paid work included, with no credit needed (CC0, see `MUSIC-LICENSE.md` in the repository). It is not exclusive: the same genre and seed give everyone the same song. Tell the user both when they ask about rights; do not promise copyright or that no platform will flag it.
