# Melody-led nocturnal reharmonization

Barry can reharmonize an existing lead melody (for example an isolated vocal line, optionally over a fixed bassline) without putting harsh rubs under the notes the singer holds. It also scores how much room a voicing leaves for the vocal and turns the chosen voicings into syncopated pluck patterns. Everything is symbolic and deterministic: it measures semitone distances and register density, not how the result sounds.

## What it does

1. **Clash-audited candidates.** For each harmonic window, Barry builds candidates from the sixth-diminished family: the tonic `m6` and `vii°7` chords, their one- and two-voice [borrows](./architecture.md), Phrygian `bII/V` and `bII7/V` turnarounds, and extended-dominant upper structures over a dominant bass. Every candidate is voiced as `sub bass + chest anchor + open upper triad`. A voicing is rejected when any voiced pitch is exactly 1 or 13 semitones from a **strong** melody note (sustained for at least 0.75 beat, or on an integer beat). Short off-beat notes only add a penalty, and notes marked `passing` are reported but allowed. If every candidate for a window rubs the melody, the window is reported as unresolved instead of being silently accepted.
2. **Fixed bass.** Pass a `bass` list (or a per-window `bass_pitch`) and the bass voice is that exact MIDI pitch; upper voices become a triad over it.
3. **Mood.** `nocturnal_minor` favors the minor tonic family and `b6`/`b2` colors and penalizes a bright major tonic. `minor_sixth_dim`, `phrygian_turnaround`, `extended_dominant` and `major` shift the preferences.
4. **Vocal-pocket score** (`score_vocal_pocket_clarity`, 0–100). Penalizes close voices in `C3..C4`, and voices within three semitones of an active melody note inside the vocal register (default `300–2500 Hz`, or `vocal_midi_range`). Rewards a sub bass (`<= B2`), a chest anchor (`110–250 Hz`), an open upper structure, and smooth voice leading.
5. **Pluck patterns** (`realize_pluck_pattern`):
   - `ee_and_ah`: hits at `+0.25`, `+0.50`, `+0.75` of every beat. Downbeats are silent except a full-voicing anchor at phrase beat 0 (every `phrase_length_beats` if set).
   - `two_step`: `+0.0`, `+1.5`, `+3.0` per 4-beat bar; `+0.0`, `+1.25` per 2-beat half-bar.

## Use it

```bash
barry nocturnal --tonic A --mood nocturnal_minor \
  --melody "0:2:69,2:2:72,4:4:76,8:4:74" \
  --bass "0:33,4:35,8:36" --pattern ee-and-ah --json
```

The same request goes to the MCP tool as JSON:

```json
{"name": "barry_nocturnal_reharm", "arguments": {
  "melody": [{"onset_beats": 0, "duration_beats": 4, "midi_pitch": 69}],
  "tonic": "A", "mood": "nocturnal_minor",
  "bass": [{"onset_beats": 0, "midi_pitch": 33}],
  "pattern": "two_step"
}}
```

Both call `barry_core::nocturnal_reharm`. The report lists, per window, the selected voicing, alternatives, rejected candidates, clash findings and pocket score, plus the pluck events when a pattern is requested.
