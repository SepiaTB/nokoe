# Disk space

Analysis for a decision (December 4, 2026). Question: do the audio and text files take up a lot of space? Do we need some kind of cleanup?

## How much it takes

Measured with real recordings:

| What | Size |
|---|---|
| Audio: two WAV files at 16 kHz and 16 bits (microphone + system) | **~220 MB per hour of meeting** (70 MB in 19 min) |
| Transcript, notes and metadata | about 50 KB per hour: negligible |
| Models (once) | 670 MB |

With one hour of meetings a day, that is about **4–5 GB a month**, almost all of it audio. It is not urgent, but in a year it adds up to 50 GB: it is worth offering cleanup.

The audio is only needed to reprocess a meeting (another transcription, voice separation) or to listen to it. The notes and the transcript, which are what gets used, take very little space.

## Options

| Option | Savings | Risk | Decision |
|---|---|---|---|
| **See how much space it takes** and **delete audio by hand** (from one meeting or from those older than N days), sending it to the Trash | Whatever is deleted | None: it is manual and can be recovered from the Trash | No decision needed: goes to the backlog |
| Delete audio automatically after N days | All old audio | Losing audio you later want to reprocess | To decide: on by default? How many days? |
| Compress to FLAC when the meeting ends (lossless) | ~50% | None in quality | To decide. There is a pure Rust encoder (`flacenc`) |
| Compress to Opus (lossy, very small) | ~90% | Some quality; needs `libopus` (C) | To decide |

**Done (D34):** see the space used and delete audio by hand.

**Recommendation:** for now, see the space used and delete audio by hand. After a few months of use, decide between automatic deletion and compression.

**Decided (December 5):** it stays manual (D34). To be reviewed after a couple of months of use.
