<h1 align="center">Murf AI Pro 2026 - AI Voiceover and Narration Studio for Windows 10/11</h1>

<p align="center"><i>Murf AI Pro 2026 generates voiceovers from text using neural AI voices, with per-sentence pitch and pacing control. This page documents system requirements, configuration paths, export engines, keyboard shortcuts, CLI flags, and known Windows fixes for content creators, e-learning developers, and podcast editors who need repeatable narration output.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0969da?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Murf AI Pro 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://snowwood1997.github.io/murf-ai-pro-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Murf AI Pro 2026 is a desktop narration workstation that converts scripts into rendered audio, then hands the result to video, podcast, and LMS pipelines as WAV, MP3, or timed SRT.

### What It Does

Takes pasted or imported text, assigns a voice per paragraph, applies pitch, pace, and emphasis controls, and renders a finished narration track with optional word-level timestamps. A timeline view lets you restitch takes without re-rendering the full script.

### Who It Is For

Instructional designers producing module narration, video editors cutting voiceover to picture, and podcast producers who need consistent host reads at scale. Teams using shared voice presets and a fixed export profile benefit most from the batch render queue.

### What Ships in the Build

The installer bundles the Murf Studio editor, the `murfcli.exe` render helper, the local voice cache manager, and the SRT/timestamp exporter. Voice packs download on first use unless pre-staged through the offline pack.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | 4-core x64, SSE4.2 | 8-core x64 (Ryzen 5 / Core i5 12th gen or better) |
| RAM | 8 GB | 16 GB |
| GPU or display | DirectX 11 GPU, 1366x768 | DirectX 12 GPU, 1920x1080 |
| Storage | 6 GB free (app + one voice pack) | 20 GB free on SSD for cached renders and packs |
| Network | 25 Mbps sustained for cloud voice streaming | 100 Mbps, wired, for batch queue renders |

## Key Features

* **Neural Voice Library** , renders text with selectable AI voices across accents, genders, and speaking styles.
* **Prosody Controls** , adjusts pitch, pace, and emphasis per sentence or per selection.
* **Timeline Restitching** , edits individual takes on the timeline without re-rendering the whole script.
* **Batch Render Queue** , processes multiple scripts against a shared voice preset in one pass.
* **Timestamp Export** , generates word-level SRT and JSON timing files alongside the audio.
* **Loudness Normalization** , conforms output to a chosen LUFS target before export.
* **Offline Voice Packs** , installs cached voices for sessions without network access.
* **Project Presets** , saves voice, pacing, and export settings as a reusable profile.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\MurfAIPro2026\config.json` | Primary application settings and active preset pointer |
| `%APPDATA%\MurfAIPro2026\presets\` | User-defined voice, pacing, and export presets |
| `%LOCALAPPDATA%\MurfAIPro2026\cache\voices\` | Downloaded and unpacked voice pack data |
| `%LOCALAPPDATA%\MurfAIPro2026\logs\` | Rolling session and render logs (default 14-day retention) |
| `%PROGRAMDATA%\MurfAIPro2026\offline\` | Machine-wide offline voice pack staging directory |
| `%APPDATA%\MurfAIPro2026\queue\` | Pending and completed batch render job manifests |

| Setting | Default | Notes |
|---------|---------|-------|
| Auto-start on login | Off | Toggle under Preferences, Startup; adds a tray entry only |
| Update channel | Stable | Options: Stable, Beta, LTS; Beta requires restart confirmation |
| Log level | Info | Set to Debug for render pipeline diagnostics; Verbose is not recommended for daily use |
| Telemetry | Basic | Basic sends crash and render-failure counters only; Off disables all reporting |
| Cache size limit | 10 GB | Voice and render cache cap; oldest entries evicted first |
| Default export format | WAV 48 kHz 24-bit | Applies to new projects unless a preset overrides |
| Loudness target | -16 LUFS | Used when Loudness Normalization is enabled |

## Engine Comparison

Murf AI Pro 2026 exposes four render backends. Numerical figures are typical for a 10-minute script on the recommended hardware.

| Engine | Mode | Throughput (10 min script) | CPU Load | When to Pick |
|--------|------|----------------------------|----------|--------------|
| Cloud Neural | Streaming | 40 to 55 s | Low (under 15%) | Best voice quality, network available |
| Cloud Neural Batch | Queued | 35 to 45 s per job | Low | Multiple scripts overnight with a shared preset |
| Local Compact | On-device | 90 to 120 s | High (60 to 80%) | Offline sessions, draft reads, privacy-sensitive scripts |
| Local Expressive | On-device | 150 to 190 s | Very high (85%+) | Offline final renders where pitch and pacing matter most |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New project | `Ctrl+N` |
| Open project | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Render current script | `F5` |
| Add to batch queue | `Ctrl+Shift+R` |
| Toggle play and pause preview | `Space` |
| Split take at playhead | `S` |
| Apply selected voice to paragraph | `Ctrl+Shift+V` |
| Export audio and SRT | `Ctrl+E` |
| Focus script text box | `Ctrl+L` |

## Command-Line Options

`murfcli.exe` ships alongside the app and drives headless renders.

| Flag | Argument | Purpose |
|------|----------|---------|
| `--input` | `<file.txt>` | Script file to render; supports UTF-8 and UTF-16 |
| `--voice` | `<name>` | Voice preset identifier from the local library |
| `--engine` | `cloud\|local-compact\|local-expressive` | Selects the render backend |
| `--pitch` | `<-12..12>` | Semitone offset applied to the whole job |
| `--pace` | `<-50..50>` | Percentage pacing adjustment |
| `--export` | `wav\|mp3\|flac` | Output container format |
| `--srt` | `<file.srt>` | Writes word-level timestamps to the given path |
| `--loudness` | `<-23..-9>` | LUFS target for normalization |

```bash
murfcli.exe --input module4.txt --voice "Ava-Neural" --engine cloud --pace -5 --export mp3 --srt module4.srt --loudness -16
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Render completed and files written |
| 2 | Invalid flag or missing required argument |
| 3 | Voice preset not found in library or offline pack |
| 5 | Network failure on a cloud engine job |
| 7 | Output path not writable |

## Troubleshooting

### Render stalls at 0% on the Cloud Neural engine

The job waits indefinitely on a blocked outbound connection to the voice endpoint.

1. Open Preferences, Network, and confirm the proxy is set to Direct or matches your corporate proxy.
2. Run the built-in connection test under Help, Diagnostics, Connection Test.
3. If it fails, switch the engine to Local Compact for the current job to unblock work.
4. Check `%LOCALAPPDATA%\MurfAIPro2026\logs\` for the endpoint error code before contacting support.

### Voice pack shows as installed but is unavailable offline

The pack entry exists in the manifest but the encrypted data was partially unpacked.

1. Close the app fully from the system tray.
2. Delete the affected folder under `%LOCALAPPDATA%\MurfAIPro2026\cache\voices\`.
3. Reopen the app and re-download the pack from Preferences, Voices.
4. Confirm the pack size matches the size shown in the offline pack listing.

### SRT timestamps drift against the audio

The exporter used the preview take instead of the rendered take.

1. Confirm the timeline contains no unrendered edits by checking for the orange edited marker.
2. Re-render the script with `F5` before exporting SRT.
3. Export through `Ctrl+E` rather than the per-take timestamp copy.
4. If drift persists, verify the project sample rate matches the export profile.

### Batch queue rejects jobs with exit code 3

The queue references a voice preset that is not on this machine.

1. Open the job manifest under `%APPDATA%\MurfAIPro2026\queue\` and note the `voice` field.
2. Install the matching voice pack or install the machine-wide offline pack under `%PROGRAMDATA%\MurfAIPro2026\offline\`.
3. Resubmit the queue from the app rather than by re-running `murfcli.exe` directly.

## FAQ

### Can Murf AI Pro 2026 render without an internet connection?

Yes, using the Local Compact or Local Expressive engines with an installed offline voice pack. Cloud Neural and Cloud Neural Batch require network access and cannot be queued offline.

### Does the SRT export include word-level or sentence-level timestamps?

Word-level by default. Sentence-level timing can be selected in the export preset when the target video editor needs coarser cues.

### Can I reuse one voice preset across multiple scripts and users?

Yes. Presets stored in `%APPDATA%\MurfAIPro2026\presets\` can be exported and shared, and batch jobs accept a preset identifier so the same voice, pacing, and loudness settings apply across scripts.

## Notes

Murf AI Pro 2026 is a product of Murf, Inc. Windows is a trademark of Microsoft Corporation. All other product names are the property of their respective owners. Feature availability and render timings depend on installed voice packs, engine selection, and local hardware.