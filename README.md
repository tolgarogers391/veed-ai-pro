<h1 align="center">Veed AI Pro - AI Video Editing and Captioning Suite for Windows 10/11</h1>

<p align="center"><i>Veed AI Pro is a desktop video editing application for Windows that combines AI-assisted trimming, captioning, background removal, and translation with preset export profiles for YouTube, TikTok, and Instagram. This page documents the requirements, configuration paths, CLI flags, shortcuts, and known issues that administrators and power users need when deploying or operating the app.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ff8c00?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Veed AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://tolgarogers391.github.io/veed-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Veed AI Pro runs as a native Win32/WinUI hybrid application under Windows 10 21H2 and later, with GPU-accelerated inference for its captioning and segmentation models. The sections below describe what the app does, who operates it, and what the default installer places on disk.

### What It Does

The editor ingests local video files or screen recordings, exposes a timeline with frame-accurate trimming, and applies AI operations to selected clips: automatic subtitle generation with word-level timestamps, subject segmentation for background removal, and translation of existing caption tracks into a target language. Exports are re-encoded using hardware or software encoders and can be constrained to platform-specific resolution, aspect ratio, and bitrate presets.

### Who It Is For

Primary operators are content creators and social media teams producing short-form vertical video, plus IT staff who pre-provision workstations and need deterministic config paths, proxy-aware networking, and a scriptable CLI. The application assumes an interactive desktop session; it is not designed for headless server deployment.

### What Ships in the Build

The installer bundles the main editor executable, a helper CLI binary, the local inference runtime and model cache downloader, a hardware encoder probe utility, and per-user configuration templates. Model weights for captioning, segmentation, and translation are downloaded on first use into the local app data directory rather than embedded in the MSIX or EXE payload.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 or later |
| CPU | 4 cores, SSE4.2, AVX2 | 8 cores / 16 threads, AVX-512 preferred |
| RAM | 8 GB | 16 GB or more for 4K timelines |
| GPU or display | DirectX 12 capable iGPU, 1280x720 | 6 GB VRAM NVIDIA RTX 20-series or newer, 1920x1080 |
| Storage | 6 GB free (app + base models) | 25 GB free on SSD for model cache and media scratch |
| Encoder support | QSV or software x264 fallback | NVENC, QSV, or AMF hardware encoder |

## Key Features

* **AI Trim Assist** , detects silent regions and scene cuts, then proposes a shortened timeline for review before commit.
* **Auto Captioning** , generates word-timestamped subtitle tracks from the audio stream and stores them as SRT or embedded tracks.
* **Background Removal** , segments the foreground subject per frame and writes an alpha matte or keyed overlay.
* **Caption Translation** , converts an existing caption track into a target language while preserving timing offsets.
* **Platform Export Presets** , re-encodes the timeline to fixed resolution, aspect ratio, and bitrate profiles for YouTube, TikTok, and Instagram.
* **Hardware Encoder Selection** , probes available NVENC, QSV, and AMF encoders and exposes them in the export panel and CLI.
* **Proxy Workflow** , builds low-resolution proxy files for scrubbing long timelines and relinks to source on export.
* **Batch Render Queue** , queues multiple export jobs with per-job preset overrides and writes a render log per job.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\VeedAIPro\config\settings.json` | Primary per-user settings, including encoder and language defaults |
| `%LOCALAPPDATA%\VeedAIPro\models\` | Downloaded inference models for captioning, segmentation, and translation |
| `%LOCALAPPDATA%\VeedAIPro\logs\` | Rolling application and CLI logs, one file per session |
| `%APPDATA%\VeedAIPro\presets\` | User-created export presets and platform profile overrides |
| `%PROGRAMDATA%\VeedAIPro\policy.json` | Machine-wide policy file for update channel and telemetry restrictions |
| `%LOCALAPPDATA%\VeedAIPro\cache\proxies\` | Generated proxy media for the current project set |

| Setting | Default | Notes |
| --- | --- | --- |
| `export.encoder` | `auto` | Accepts `auto`, `nvenc`, `qsv`, `amf`, or `x264`; `auto` probes hardware first |
| `captions.language` | `en-US` | Base language for speech recognition; overridden per project |
| `translate.target` | `es-ES` | Default target for caption translation |
| `updates.channel` | `stable` | `stable`, `beta`, or `pinned`; `pinned` freezes to installed build |
| `telemetry.enabled` | `true` | Toggle respected only when `policy.json` allows it |
| `logging.level` | `info` | `error`, `warn`, `info`, or `debug`; debug increases log volume |
| `startup.minimizeToTray` | `false` | Launch to tray instead of opening the editor window |

## Format Comparison

| Export Preset | Target Aspect | Resolution Cap | Video Bitrate (target) | When to Pick |
| --- | --- | --- | --- | --- |
| YouTube 1080p | 16:9 | 1920x1080 | 12 Mbps H.264 / 20 Mbps HEVC | Long-form uploads with standard landscape timeline |
| YouTube 4K | 16:9 | 3840x2160 | 45 Mbps HEVC | High-detail footage where hardware encoder is available |
| TikTok Vertical | 9:16 | 1080x1920 | 8 Mbps H.264 | Short vertical clips prioritizing upload speed |
| Instagram Reels | 9:16 | 1080x1920 | 10 Mbps H.264 | Reels with tighter bitrate ceiling and shorter duration |
| Instagram Feed | 4:5 | 1080x1350 | 8 Mbps H.264 | Static-crop feed posts within the 4:5 safe frame |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Import media files | `Ctrl+I` |
| Split clip at playhead | `Ctrl+K` |
| Delete selected clip | `Delete` |
| Add marker at playhead | `M` |
| Toggle caption track visibility | `Ctrl+Shift+C` |
| Generate captions for selection | `Ctrl+Shift+G` |
| Open export dialog | `Ctrl+E` |
| Queue current timeline for batch render | `Ctrl+Shift+E` |
| Undo last edit | `Ctrl+Z` |
| Toggle proxy preview | `Ctrl+Shift+P` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--input` | file path | Source video file to process |
| `--preset` | preset name | Named export preset such as `tiktok-vertical` or `youtube-1080p` |
| `--captions` | `auto` or language code | Generate captions using speech recognition in the given language |
| `--translate` | language code | Translate existing captions into the target language |
| `--remove-bg` | `none`, `matte`, `keyed` | Background removal mode applied per frame |
| `--encoder` | encoder id | Override encoder selection (`nvenc`, `qsv`, `amf`, `x264`) |
| `--output` | file path | Destination file for the rendered export |
| `--log-level` | level | Set CLI log verbosity for the current invocation |

```bash
veedctl.exe --input "C:\media\clip.mp4" --preset tiktok-vertical --captions auto --translate es-ES --output "C:\media\clip_es.mp4"
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Render completed and output written |
| `2` | Invalid argument or preset name |
| `3` | Input media could not be decoded |
| `4` | Encoder initialization failed |
| `5` | Model download or license check failed |

## Troubleshooting

### Caption generation stalls at "loading model"

The first captioning run downloads model weights, and a blocked proxy or restrictive firewall prevents the download from finishing. 1. Confirm the machine can reach the model CDN through the configured system proxy. 2. Set the proxy under Windows Settings, Internet Options, Connections, LAN settings. 3. Restart Veed AI Pro so the downloader re-reads proxy config. 4. Check `%LOCALAPPDATA%\VeedAIPro\logs\` for a downloader error line. 5. If behind an authenticated proxy, pre-seed `%LOCALAPPDATA%\VeedAIPro\models\` from a working machine.

### Export fails with encoder initialization error

Hardware encoders can fail if the GPU driver is older than the app expects or if another process holds an exclusive encoder session. 1. Open the export dialog and switch `export.encoder` to `x264` to confirm the timeline decodes. 2. Update the GPU driver to the vendor's current Studio or Adrenalin release. 3. Close other apps using NVENC or QSV, including screen recorders and streaming tools. 4. Retry the export and check the render log in `%LOCALAPPDATA%\VeedAIPro\logs\` for the failing encoder id.

### Background removal produces flickering edges

Per-frame segmentation can oscillate on low-contrast edges or when the subject crosses frame boundaries. 1. Enable temporal smoothing in the background removal panel. 2. Set the matte output mode instead of a hard keyed cutout. 3. Reduce proxy resolution so the segmenter sees full-resolution frames during export. 4. Increase the minimum subject area so small background objects are not promoted to foreground.

### App launches to a blank editor window

A corrupted per-user `settings.json` or a stale GPU shader cache can produce an empty window on startup. 1. Rename `%LOCALAPPDATA%\VeedAIPro\config\settings.json` to `settings.json.bak`. 2. Delete the folder `%LOCALAPPDATA%\VeedAIPro\cache\shaders\`. 3. Launch the app and let it regenerate defaults. 4. If the window remains blank, start with the `--log-level debug` flag from the CLI to capture initialization errors.

## FAQ

### Can Veed AI Pro use a different language model for translation than the one used for captions?

Yes. Caption language and translation target are stored separately as `captions.language` and `translate.target`, and the CLI exposes them via `--captions` and `--translate`. The segmenter and translation models are independent downloads, so you can install only the ones you use.

### Does the batch render queue run while the editor window is closed?

The queue is processed by the helper service, which continues running after the editor window closes as long as `startup.minimizeToTray` is enabled and the tray icon remains active. Closing from the tray icon stops the queue and marks any in-progress job as interrupted in its render log.

### Where are exported files written by default?

Interactive exports default to the project folder, while CLI exports write exactly to the path given to `--output`. Preset overrides such as `tiktok-vertical` do not change the destination, only the encoding parameters and aspect ratio.

## Notes

Veed AI Pro is a commercial product of its respective vendor. Windows, NVIDIA, Intel, and AMD are trademarks of their owners. Configuration paths, CLI flags, and defaults described here reflect the current stable channel and may shift between major versions; verify against the installed build before scripting deployments.