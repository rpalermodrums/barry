//! Multi-candidate deterministic Barry Harris reharmonizer (always retains unchanged baseline).

use amadeus_core::{Chord, ChordQuality, Interval, Rational, TimedEvent, Timeline};
use serde::{Deserialize, Serialize};

use crate::genesis::four_brothers;
use crate::sixth_dim::map_chord_to_scales;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReharmTechnique {
    Baseline,
    SixthDimExpansion,
    FourBrothersTritoneSub,
    FourBrothersBackdoorSub,
    DiminishedPassingBridge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReharmCandidate {
    pub technique: ReharmTechnique,
    pub label: String,
    pub progression: Timeline<Chord>,
}

/// Produce competing Barry Harris reharmonization candidates alongside the unchanged baseline.
pub fn reharmonize_progression(progression: &Timeline<Chord>) -> Vec<ReharmCandidate> {
    let mut out = vec![ReharmCandidate {
        technique: ReharmTechnique::Baseline,
        label: "Unchanged baseline progression".into(),
        progression: progression.clone(),
    }];

    // 1. 6th-Diminished Expansion: split >= 2-beat spans into Tonic -> Passing Dim7 -> Tonic
    let mut expanded = Vec::new();
    for ev in progression.events() {
        if ev.duration >= Rational::from_int(2) {
            let mappings = map_chord_to_scales(&ev.value);
            let sc = mappings[0].scale;
            let half = ev.duration / Rational::from_int(2);
            let quarter = half / Rational::from_int(2);
            expanded.push(TimedEvent::new(ev.onset, half, ev.value.clone()));
            expanded.push(TimedEvent::new(ev.onset + half, quarter, sc.diminished_chord()));
            expanded.push(TimedEvent::new(
                ev.onset + half + quarter,
                quarter,
                sc.tonic_chord(),
            ));
        } else {
            expanded.push(ev.clone());
        }
    }
    out.push(ReharmCandidate {
        technique: ReharmTechnique::SixthDimExpansion,
        label: "6th-Diminished passing chord expansion on static bars".into(),
        progression: Timeline::from_events(expanded),
    });

    // 2. Four-Brothers Tritone Sub (swap dominant 7ths with sibling 6 semitones away)
    let mut tritone_evs = Vec::new();
    for ev in progression.events() {
        let mut c = ev.value.clone();
        if let Some(brothers) = four_brothers(&c) {
            if let Some(sub) = brothers
                .into_iter()
                .find(|b| (b.root.chroma() as i16 - c.root.chroma() as i16).rem_euclid(12) == 6)
            {
                c = sub;
            }
        }
        tritone_evs.push(TimedEvent::new(ev.onset, ev.duration, c));
    }
    out.push(ReharmCandidate {
        technique: ReharmTechnique::FourBrothersTritoneSub,
        label: "Family of Four Dominants — tritone sibling substitution".into(),
        progression: Timeline::from_events(tritone_evs),
    });

    // 3. Four-Brothers Backdoor Sub (swap dominant 7ths with sibling +3 semitones up, e.g. G7 -> Bb7)
    let mut backdoor_evs = Vec::new();
    for ev in progression.events() {
        let mut c = ev.value.clone();
        if let Some(brothers) = four_brothers(&c) {
            if let Some(sub) = brothers
                .into_iter()
                .find(|b| (b.root.chroma() as i16 - c.root.chroma() as i16).rem_euclid(12) == 3)
            {
                c = sub;
            }
        }
        backdoor_evs.push(TimedEvent::new(ev.onset, ev.duration, c));
    }
    out.push(ReharmCandidate {
        technique: ReharmTechnique::FourBrothersBackdoorSub,
        label: "Family of Four Dominants — backdoor sibling substitution (+m3)".into(),
        progression: Timeline::from_events(backdoor_evs),
    });

    // 4. Diminished Passing Bridge: insert chromatic dim7 between chords whose roots move by a whole step
    let evs = progression.events();
    let mut bridge_evs = Vec::new();
    for i in 0..evs.len() {
        let cur = &evs[i];
        if i + 1 < evs.len() && cur.duration >= Rational::from_int(2) {
            let next = &evs[i + 1];
            let step = (next.value.root.chroma() as i16 - cur.value.root.chroma() as i16).rem_euclid(12);
            if step == 2 || step == 10 {
                let pass_root = if step == 2 {
                    cur.value.root.transpose(Interval::A1).simplify()
                } else {
                    cur.value.root.transpose(-Interval::A1).simplify()
                };
                let cut = cur.duration - Rational::ONE;
                bridge_evs.push(TimedEvent::new(cur.onset, cut, cur.value.clone()));
                bridge_evs.push(TimedEvent::new(
                    cur.onset + cut,
                    Rational::ONE,
                    Chord::new(pass_root, ChordQuality::Diminished7),
                ));
                continue;
            }
        }
        bridge_evs.push(cur.clone());
    }
    out.push(ReharmCandidate {
        technique: ReharmTechnique::DiminishedPassingBridge,
        label: "Chromatic diminished-7th passing bridges between whole-step roots".into(),
        progression: Timeline::from_events(bridge_evs),
    });

    out
}
