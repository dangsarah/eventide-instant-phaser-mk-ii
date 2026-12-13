<h1 align="center">Eventide Instant Phaser Mk Ii - Analog Phaser Plugin on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3fb950?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Eventide Instant Phaser Mk Ii - phaser plugin, rackmount emulation, mixing processor, modulation effect</i></p>

<p align="center"><img src="./assets/cover.png" alt="Eventide Instant Phaser Mk Ii on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Open Install Guide</h2>

<p align="center">
  <a href="https://dangsarah.github.io/eventide-instant-phaser-mk-ii/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Eventide Instant Phaser Mk Ii

Eventide Instant Phaser Mk II is a Windows VST/AU/AAX plugin that recreates the 1970s Eventide rackmount phaser for tracks and buses. It pairs the original sweeping character with modern controls for mixing engineers.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel or AMD dual-core 2.0 GHz | Intel or AMD quad-core 2.5 GHz |
| RAM | 4 GB | 8 GB |
| GPU or network | No GPU requirement, internet for activation | Internet for license activation |
| Storage | 200 MB free | 500 MB free |
| Plugin format | VST3 or AAX host | VST3 host with sidechain support |

## Recipes

### Recipe 1: Insert the phaser on a vocal bus

Add the classic sweep to a stacked vocal group without washing out the dry signal.

1. Create a bus in your DAW and route all vocal tracks to it.
2. Insert Instant Phaser Mk II on the bus in the first insert slot.
3. Set Mix to 30 percent and Rate low so the sweep stays behind the lead.
4. Automate Depth between verses to keep choruses wider.

**Gotcha:** Bus processing applies to every vocal, so pull back Depth before the phaser smears consonants.

### Recipe 2: Print a stereo phaser effect to audio

Bake the modulation into a file so you can chop and edit it freely.

1. Route the source track through Instant Phaser Mk II on an aux return.
2. Enable the plugin's stereo mode and set LFO phase offset to taste.
3. Arm a new audio track and record the return in real time.
4. Trim the printed region and mute the original source.

**Gotcha:** Print at the same sample rate as the session, since resampling a modulated signal later shifts the sweep timing.

### Recipe 3: Save a preset for guitar rhythm

Store your favorite settings so every rhythm guitar take starts from the same place.

1. Dial Rate, Depth, and Feedback on a clean guitar track.
2. Open the preset menu in the plugin toolbar.
3. Choose Save As and name it with the song and part, such as Bridge_Rhythm.
4. Browse the user preset folder next time instead of rebuilding the sound.

**Gotcha:** Presets store absolute parameter values, so a preset tuned against one amp will sweep differently on another.

### Recipe 4: Sync the LFO to your project tempo

Lock the modulation cycle to the beat so the sweep lands on the grid.

1. Click the Sync button in the LFO section.
2. Pick a note division from the rate menu, such as 1/4 or 1/8.
3. Confirm the host reports tempo to the plugin in its transport.
4. Adjust Depth while the track plays against the drum bus.

**Gotcha:** Sync follows the host transport, so a tempo change after printing shifts the printed sweep out of time.

### Recipe 5: Run a parallel wet/dry blend on a synth pad

Keep the pad intact and layer the phaser underneath it.

1. Duplicate the pad track and insert Instant Phaser Mk II on the copy.
2. Set the copy's fader to minus 10 dB as a starting blend.
3. Widen the plugin's stereo spread on the duplicate only.
4. Flip polarity on one copy and check the mono sum.

**Gotcha:** Parallel copies drift out of phase unless the plugin reports zero added latency, so check the host delay report.

### Recipe 6: Automate feedback for a riser

Push the resonance up over an eight-bar build to create tension.

1. Select the Feedback parameter and enable host automation.
2. Draw a curve from zero to about 70 percent across the build bars.
3. Hold the curve steady through the drop to avoid a runaway peak.
4. Limit the return path or ride the fader if feedback spikes.

**Gotcha:** High feedback with long decay can self-oscillate, so automate a ceiling rather than a straight ramp.

## FAQ

### Does Instant Phaser Mk II support sidechain input?

The plugin exposes a sidechain input in hosts that allow it, so the LFO can be retriggered from an external key source rather than free-running.

### Which plugin formats does the Windows installer include?

The installer places VST3 and AAX versions in their standard folders, and the AU build is macOS only, so Windows users rely on VST3 or AAX hosts.
​
### Can I run multiple instances on one bus?

Yes, each instance loads independently and keeps its own preset and automation, so chaining two instances gives a deeper multi-stage sweep.

### Where are user presets stored on Windows?

User presets save to the Eventide preset folder under your user profile, and the in-plugin browser reads that folder on launch.

## Notes

Eventide, Instant Phaser, and related marks are trademarks of Eventide Inc. This page describes the Windows plugin from Eventide Audio and does not imply any affiliation beyond the vendor's own product.

<!-- m:f5f30e8eb3 -->

