<h1 align="center">Canon Digital Photo Pro 4 - RAW Photo Workflow Software for Windows 10/11</h1>

<p align="center"><i>Canon Digital Photo Pro 4 is a Windows application for editing and organizing RAW files from Canon cameras, covering exposure, white balance, lens correction, and JPEG/TIFF export. This page documents requirements, configuration paths, shortcuts, CLI flags, and troubleshooting for photographers and post-processing admins who manage Canon RAW workflows.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ffa500?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Canon Digital Photo Pro 4 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://yivargas7308.github.io/canon-digital-photo-pro-4/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Canon Digital Photo Pro 4 (DPP 4) is Canon's first-party RAW converter and browser for Windows. It reads CR2, CR3, and HEIF/RAW burst files, applies non-destructive adjustments, and exports finished images to JPEG or TIFF. The sections below cover operational details an admin or power user needs before deploying it on a workstation.

### What It Does

DPP 4 opens Canon RAW files, applies exposure, white balance, tone curve, lens aberration correction, and digital lens optimizer adjustments, then renders the result to JPEG, TIFF, or DNG. Edits stay in a recipe sidecar until export, so original RAW files are never overwritten.

### Who It Is For

Photographers and imaging admins working with Canon EOS, EOS R, PowerShot, and Cinema EOS files. It suits desks that need Canon-accurate color rendering and lens profiles without a subscription, and it pairs well with a separate cataloging tool for large libraries.

### What Ships in the Build

The installer provides the DPP 4 editor, the Digital Photo Professional browser, the Canon RAW codec for Windows Explorer previews, and the `DPP4CLI.exe` helper binary. A separate EOS Utility package handles tethered capture and is not bundled.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (version 1809) | Windows 11 23H2 or later |
| CPU | Intel Core i3 or AMD equivalent, 2 cores | Intel Core i7 / AMD Ryzen 7, 6+ cores |
| RAM | 8 GB | 16 GB or more for multi-image batch jobs |
| GPU / Display | DirectX 11 GPU, 1280x768 display | Discrete GPU, 1920x1080 or higher, 100% sRGB |
| Storage | 4 GB free on system drive | SSD with 20 GB+ scratch space for batch export |
| RAW support | CR2 and CR3 from supported bodies | CR3, HEIF, and Dual Pixel RAW from recent EOS R bodies |

## Key Features

* **Non-destructive RAW editing** , stores adjustments in a recipe file so originals stay untouched until export.
* **Digital Lens Optimizer** , applies Canon lens profiles to correct diffraction and aberration across the frame.
* **Batch conversion** , renders selected images to JPEG or TIFF with shared recipe settings.
* **Dual Pixel RAW processing** , adjusts focus microadjustment and bokeh shift on supported bodies.
* **HDR and panorama merge** , combines bracketed or overlapping frames into a single output image.
* **Color space selection** , exports to sRGB, Adobe RGB, or a custom working space per batch.
* **Compositing tool** , merges multiple RAW exposures into one image with per-layer recipes.
* **Recipe copy and paste** , transfers full adjustment sets between images in the browser.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Canon\Digital Photo Professional\4.0` | Per-user settings, workspace layout, and preview cache |
| `%APPDATA%\Canon\Digital Photo Professional\4.0\Recipe` | Saved editing recipes and adjustment presets |
| `%LOCALAPPDATA%\Canon\Digital Photo Professional\4.0\Cache` | Thumbnail and preview cache; safe to clear |
| `%PROGRAMDATA%\Canon\Digital Photo Professional\4.0` | Shared lens profile database and color profile packs |
| `%PROGRAMDATA%\Canon\DPP4CLI` | CLI job history and default argument files |
| `%USERPROFILE%\Pictures\DPP Export` | Default export destination for finished JPEG/TIFF files |

| Setting | Default | Notes |
|---------|---------|-------|
| Preview cache size | 2 GB | Raise on SSD workstations handling 500+ image batches |
| Export color space | sRGB | Switch to Adobe RGB for print workflows |
| Auto-start with Windows | Disabled | Toggle via Preferences > General > Startup |
| Update channel | Stable | Optional "Early access" channel for new body support |
| Log verbosity | Warning | Set to Information when diagnosing render failures |
| Recipe auto-save interval | 5 minutes | Lower for long culling sessions |
| Telemetry / usage report | On | Disable under Preferences > Privacy |

## Format Comparison

| Output format | Bit depth | Approx. export speed (24 MP CR3) | Compression | Best for |
|---------------|-----------|----------------------------------|-------------|----------|
| JPEG (quality 10) | 8-bit | ~1.1 s per image | Lossy | Web delivery and client proofs |
| JPEG (quality 5) | 8-bit | ~0.8 s per image | Lossy, aggressive | Fast internal culling |
| TIFF (16-bit) | 16-bit | ~2.6 s per image | Lossless or LZW | Retouching handoff and print |
| TIFF (8-bit) | 8-bit | ~1.9 s per image | Lossless | Legacy pipeline compatibility |
| PNG (16-bit) | 16-bit | ~3.4 s per image | Lossless | Archival screenshots and overlays |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open selected image in edit window | Ctrl+E |
| Previous / next image in browser | Left / Right arrow |
| Zoom to fit | Ctrl+0 |
| Zoom to 100% | Ctrl+1 |
| Copy recipe from selected image | Ctrl+Shift+C |
| Paste recipe to selected images | Ctrl+Shift+V |
| Batch process selected images | Ctrl+B |
| Start slideshow | F11 |
| Rotate image left / right | Ctrl+[ / Ctrl+] |
| Open Preferences | Ctrl+K |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-i` | `<folder>` | Input folder of RAW files for batch processing |
| `-o` | `<folder>` | Output folder for rendered images |
| `-f` | `jpeg\|tiff\|png` | Output format selection |
| `-q` | `1-10` | JPEG quality level, ignored for TIFF and PNG |
| `-r` | `<file.dpp>` | Apply a saved recipe file to every input |
| `-s` | `<color space>` | Working and output color space (sRGB, AdobeRGB) |
| `-b` | none | Suppress UI, run headless batch |
| `-l` | `<path>` | Write a job log to the given file |

```bash
DPP4CLI.exe -i "D:\Shoots\2024-05-12" -o "D:\Exports\JPEG" -f jpeg -q 9 -r "D:\Recipes\wedding.dpp" -b -l "D:\Logs\dpp.log"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Batch completed, all frames rendered |
| 1 | Input folder missing or unreadable |
| 2 | Recipe file failed to load |
| 3 | One or more frames failed to render |
| 4 | Output folder not writable |

## Troubleshooting

### Thumbnails render as gray placeholders in the browser

The preview cache is stale or the RAW codec is not registered for Explorer.

1. Close DPP 4 and any open Explorer windows.
2. Delete the contents of `%LOCALAPPDATA%\Canon\Digital Photo Professional\4.0\Cache`.
3. Reinstall the Canon RAW codec from the DPP 4 installer's optional components.
4. Reopen DPP 4 and let the browser rebuild thumbnails for the current folder.

### Batch export stops with a "lens profile not found" error

The selected body and lens combination lacks an installed profile in the shared profile pack.

1. Open Preferences > Lens and confirm the lens model matches the shooting metadata.
2. Update the lens profile pack under `%PROGRAMDATA%\Canon\Digital Photo Professional\4.0` via the Canon support site.
3. Clear the Digital Lens Optimizer checkbox for the affected frame and re-run the batch.
4. Re-apply the lens profile now that the pack is present.

### DPP 4 fails to launch after a Windows 11 update

A conflicting printer or scanner driver or a stale DirectX context blocks startup.

1. Launch once with the `-ResetSettings` shortcut to clear per-user preferences.
2. Confirm the GPU driver is current and DirectX 11 feature level 11_0 is supported.
3. Temporarily disconnect USB printers and scanners, then relaunch.
4. If the crash persists, run the Canon uninstall utility and reinstall to a non-removable drive.

### Tethered folders do not refresh automatically

Watch folders configured in Preferences stop polling when the network path changes.

1. Open Preferences > Watched Folders and re-add the folder with its current UNC path.
2. Confirm the account running DPP 4 has read and write access to the share.
3. Restart the EOS Utility bridge if tethered capture is in use.
4. Trigger a manual refresh with F5 in the browser and confirm new files appear.

## FAQ

### Why does DPP 4 refuse to open .cr3 files while older .cr2 files still work?

CR3 support depends on the installed body database. If your camera body ships with a newer firmware, update DPP 4 to the current release and run the installer's body database refresh; older builds only know shipped-at-release camera IDs.

### How can I migrate saved recipes and presets to a second workstation?

Copy the `Recipe` folder under `%APPDATA%\Canon\Digital Photo Professional\4.0` from the source machine to the same path on the target, after closing DPP 4 on both. Body-specific and lens-specific tokens in the recipes resolve automatically on the target if the shared profile pack is installed.

### Does the CLI respect the same recipe files I use in the GUI?

Yes, but only recipes saved with the current version. Recipes exported from DPP 3 are read-only in the GUI and are rejected by `DPP4CLI.exe`. Re-save them from the DPP 4 edit window to migrate, then use the resulting `.dpp` files as `-r` arguments.

## Notes

Canon, Digital Photo Professional, EOS, and CR3 are trademarks or registered trademarks of Canon Inc. This page is an operational reference for the Windows 10/11 build of Canon Digital Photo Pro 4; behavior and available features may depend on the installed camera body, lens profile pack, and DPP 4 build version.