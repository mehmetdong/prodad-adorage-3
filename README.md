<h1 align="center">Prodad Adorage 3 - Video Effects and Transition Plugin on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Prodad Adorage 3 - video effects plugin, transition library, multi-layer compositing, timeline keyframing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Prodad Adorage 3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Launch the Installer</h2>

<p align="center">
  <a href="https://mehmetdong.github.io/prodad-adorage-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added 120 new transition presets to the Dissolve and Light Leaks categories, bringing the bundled library to over 4000 effects.
* Fixed a crash when applying multi-layer composites on 4K timelines in Premiere Pro 2024 and later.
* Improved GPU render throughput by roughly 18 percent on titles using three or more stacked effect layers.
* Removed the legacy 32-bit effect host bridge, so only 64-bit host applications load the plugin.
* Updated the preset browser to remember the last used category and search term between sessions.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | 120 new transitions, 4K composite crash fix, GPU speedup |
| 2026.1 | 2026-01-14 | Timeline keyframe curves, preset browser search, host updates |
| 2025.4 | 2025-11-19 | Multi-layer compositing rebuild, 30 new particle effects |
| 2025.3 | 2025-09-02 | Export preset bundles, color space fixes, installer cleanup |
| 2025.2 | 2025-06-24 | HDR timeline support, 64-bit bridge removal, UI refresh |

## Core features

* Ships more than 4000 preset effects and transitions organized into browsable categories.
* Supports multi-layer compositing with per-layer blend modes and opacity curves.
* Provides timeline keyframing for effect parameters, including easing and hold interpolation.
* Exposes effect parameters directly in the host application's controls panel for real-time adjustment.
* Renders through GPU acceleration where the host and graphics driver support it.
* Includes transition libraries for dissolves, wipes, light leaks, particles, and camera-style moves.
* Saves and loads custom effect chains as reusable preset bundles.
* Runs as a 64-bit plugin across common Windows editing hosts, including Premiere Pro, After Effects, and DaVinci Resolve.

## Migration from previous versions

Version 2026.2 drops the legacy 32-bit host bridge and changes the preset bundle format to `.adoragepack`, which older releases cannot read. Settings now live under `%APPDATA%\Prodad\Adorage3\` instead of the previous `Adorage2` folder, and any custom chains created in 2024 or earlier need to be re-exported from the old installation before you uninstall it.

To upgrade, open the previous version, export your custom effect chains and favorites through Presets > Export Bundle, and keep that folder handy. Uninstall the older release, run the 2026.2 installer, then use Presets > Import Bundle to bring your chains back. The importer also picks up settings from `%APPDATA%\Prodad\Adorage2\` if that folder is still present, so a manual backup is optional but recommended.

## FAQ

### Can I keep an older release installed alongside 2026.2?

No. Both versions register the same plugin identifiers in the host application, and the newer installer removes the older registration during setup. Export your presets first if you need to roll back later.

### Why do my custom transitions show up as missing after upgrading?

Chains saved in the pre-2026 format are not converted automatically. Open the old version once, export them as a bundle, and import that bundle into 2026.2.
​
### Does the plugin still work with 32-bit editing hosts?

No. The 32-bit host bridge was removed in 2026.2, so only 64-bit host applications can load it. Hosts that still run in 32-bit mode need to be upgraded first.

### Where are my favorites and recent presets stored now?

Favorites, recent presets, and browser state are stored in `%APPDATA%\Prodad\Adorage3\`. Copying that folder to another machine carries your setup over without re-importing bundles.

## Notes

Prodad and Adorage are trademarks of their respective owner. Host application names such as Premiere Pro, After Effects, and DaVinci Resolve are referenced for compatibility information only. Feature availability can differ between host applications and driver versions.

<!-- m:f5e0967220 -->
