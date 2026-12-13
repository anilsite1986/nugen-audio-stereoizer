<h1 align="center">Nugen Audio Stereoizer - Stereo Width Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6f42c1?style=flat" alt="Release 2026"></p>

<p align="center"><i>Nugen Audio Stereoizer - stereo width plugin, mono compatibility, mastering tool, VST3 AAX</i></p>

<p align="center"><img src="./assets/cover.png" alt="Nugen Audio Stereoizer on Windows, reference page banner" width="100%"></p>

<h2 align="center">One-Click Setup</h2>

<p align="center">
  <a href="https://anilsite1986.github.io/nugen-audio-stereoizer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Nugen Audio Stereoizer

Nugen Audio Stereoizer is a stereo width plugin from Nugen Audio for mixing and mastering. It widens or narrows a mix while preserving mono compatibility, so widened material still folds down cleanly on mono playback systems.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | Any display, no GPU needed | Discrete GPU for large sessions |
| Storage | 200 MB free | 500 MB free |
| Plugin formats | VST3 host | VST3 or AAX host with sidechain support |

## Recipes

### Recipe 1: Widen a stereo mix bus without losing mono punch

Broaden the master bus while keeping the center solid in mono.

1. Insert Stereoizer on the mix bus as a VST3 plugin.
2. Set the width control to around 120 to 130 percent.
3. Solo the mono check in your host and compare against bypass.
4. Trim the low band width if the bass loses focus.

**Gotcha:** Extreme widening above 150 percent smears transients even when the mono sum reads clean.

### Recipe 2: Narrow an overly wide synth pad

Pull in a pad that dominates the sides and masks vocals.

1. Insert Stereoizer on the pad channel.
2. Reduce the width control below 100 percent until the pad sits back.
3. Adjust the frequency-dependent width so highs stay open.
4. A/B against the full mix at the same level.
​
**Gotcha:** Narrowing the pad also narrows its reverb tail, so check the send return separately.

### Recipe 3: Keep mono compatibility on a mastering chain

Verify the widened master folds down without phase cancellation.

1. Add Stereoizer as the last insert before your limiter.
2. Widen moderately, then enable the host mono monitor.
3. Sweep the frequency-dependent width bands while listening in mono.
4. Print a mono reference and compare loudness-matched against the stereo file.

**Gotcha:** A clean mono sum does not guarantee translation on small speakers, so check on a single driver too.

### Recipe 4: Save a widened vocal doubler preset

Store a repeatable setting for doubled vocal stacks.

1. Dial in width and frequency-dependent settings on the vocal bus.
2. Open the plugin preset menu and choose Save As.
3. Name the preset and save it to your user preset folder.
4. Recall it on the next session via the preset browser.

**Gotcha:** Host-specific preset formats do not transfer, so save a VST3 preset and an AAX preset separately.

### Recipe 5: Widen only the high band on a drum bus

Add air and cymbal spread without widening kicks and snares.

1. Insert Stereoizer on the drum bus.
2. Set the frequency-dependent width to affect highs only.
3. Raise high-band width until cymbals open up.
4. Confirm the kick and snare stay centered in mono.

**Gotcha:** Overlapping crossover points between bands can thin the snare body, so nudge the split frequency.

### Recipe 6: Gain-match a widened version for fair comparison

Compare widened and dry versions at equal perceived loudness.

1. Note the output level with Stereoizer bypassed.
2. Engage widening and use the output trim to match the bypassed level.
3. Toggle bypass repeatedly at the matched gain.
4. Keep the setting only if the widened version still wins.

**Gotcha:** Widening often raises perceived level, so unmatched A/B tests favor the processed version.

## FAQ

### Does Stereoizer work as a VST3 in Reaper and Studio One on Windows?
​
Yes. Install the 64-bit VST3 build and rescan plugins in your host. Both Reaper and Studio One list Stereoizer under Nugen Audio after the scan completes.

### Can Stereoizer widen a mono source?

No. A mono track has no side information to spread. Place it on a stereo bus or use it after a stereo widener or doubler that creates side content.

### How does the frequency-dependent width control differ from the main width knob?

The main knob sets overall width. The frequency-dependent controls let you widen or narrow separate bands, so you can open highs while keeping lows tight.

### Do Stereoizer presets carry over between VST3 and AAX versions?

Presets are stored per plugin format. Export or save presets inside each format you use, then reload them in the matching version of the plugin.

## Notes

Nugen Audio Stereoizer is a commercial plugin developed by Nugen Audio. Windows, VST3, AAX, Reaper, and Studio One are trademarks of their respective owners. Plugin behavior and formats may change between releases, so confirm details against the current Nugen Audio documentation.

<!-- m:02a43363ef -->
