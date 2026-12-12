# GODFATHER

[![Latest release](https://img.shields.io/github/v/release/sidrxd/godfather?label=release&style=flat&labelColor=1c1e21&color=f2c94c)](https://github.com/sidrxd/godfather/releases/latest)
[![Total downloads](https://img.shields.io/github/downloads/sidrxd/godfather/total?label=downloads&style=flat&labelColor=1c1e21&color=f2c94c)](https://github.com/sidrxd/godfather/releases)
[![Stars](https://img.shields.io/github/stars/sidrxd/godfather?label=stars&style=flat&labelColor=1c1e21&color=f2c94c)](https://github.com/sidrxd/godfather/stargazers)
[![Release build](https://img.shields.io/github/actions/workflow/status/sidrxd/godfather/release.yml?label=release%20build&style=flat&labelColor=1c1e21)](https://github.com/sidrxd/godfather/actions/workflows/release.yml)
[![License: GPL-3.0](https://img.shields.io/github/license/sidrxd/godfather?style=flat&labelColor=1c1e21&color=f2c94c)](LICENSE)

<a href="https://buymeacoffee.com/godfatherx"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="48"></a>

GODFATHER runs your own copy of an Xbox Series title on a Windows PC, tuned for high frame rates, stable VRAM use and an easy setup.

> **No game files are included.** This repository and its releases contain no game code, assets, saves, caches or proprietary SDK binaries. Bring your own copy of the Xbox Series title. GODFATHER is independent of the game's developer and publisher.

## Requirements

- An **NVIDIA GeForce RTX** card. AMD and Intel cards are not supported: AMD cards often crash in the driver's shader compiler.
- Windows 10 or 11 x64 and a CPU with AVX2 (x86-64-v3).
- A Direct3D 12 driver with Shader Model 6.6 and Resource Binding Tier 3. Hardware ray tracing needs DXR.
- Microsoft Edge WebView2, for the launcher.

## Install

1. From the [latest release](https://github.com/sidrxd/godfather/releases/latest), download `GODFATHER-Setup.exe` (installer) or `godfather-win64.zip` (portable), and `SHA256SUMS.txt`.
2. Check the download against `SHA256SUMS.txt` with `Get-FileHash -Algorithm SHA256 <file>`.
3. Install to a folder of its own, or extract the ZIP to a writable folder outside the game folder.

The launcher looks for a new release when it starts; click the version in its title strip to install it. To keep the launcher's settings beside it, create an empty `godfather-portable.txt` next to `godfather-launcher.exe` before the first start.

## Play

1. Start `godfather-launcher.exe` (keep it beside `godfather.exe`) and choose your game folder.
2. **PC Setup** opens on the first start. It checks the pagefile, NVIDIA shader cache, GPU scheduling, driver, game files, overlays and memory; **Apply all recommended** fixes them in one go. It also imports saves from another build.
3. On **Runtimes**, install what is missing: the Direct3D 12 Agility SDK, plus DLSS, Streamline, FidelityFX or SDL3 for the features you use. Downloads are checked against pinned SHA-256 digests.
4. Choose graphics options on **Play** and press **PLAY**. Settings save automatically.

The first start translates shaders and takes longer; later starts reuse the cache. **Prepare Shaders** in the launcher does this ahead of time.

## Features

- **Upscaling and frame generation:** DLSS (including DLAA and Ray Reconstruction), FSR, and DLSS Frame Generation 2×–4× with Reflex, unlocked on RTX 20/30/40 cards by the built-in MFG-Unlocker.
- **Any screen shape:** 21:9, 32:9 and 16:10 with the HUD laid out to fit. Turn on **Ultrawide** in the graphics settings.
- **Keyboard and mouse:** raw 1:1 mouse aim, per-vehicle controls, PC key prompts and a live **F10 → Controls** editor. Set the game's own control scheme to **Classic** so the prompts match.
- **Screen effects:** motion blur, depth of field, vignettes, dark screen edges and heat haze can each be turned off in **Settings → Graphics**.
- **Mods:** `.dll` and `.asi` files in a `mods` folder beside `godfather.exe` load before the game. Mods get full access to your PC, so use only ones you trust.

**Hotkeys:** `F5` force on foot · `F6` cursor lock · `F7` first person · `F8` vehicle camera centering · `[` `]` aim sensitivity · `F9` performance HUD · `F10` settings · `Alt+Enter` borderless fullscreen.

## Troubleshooting

- Open **PC Setup** again and apply what it recommends.
- The **Console** tab shows the log. Long frames are logged as `hitch: frame interval`.
- `godfather.exe config` shows where saves and caches are kept.
- If the mouse pointer stays visible while you use a controller, set `GODFATHER_HIDE_PAD_CURSOR=1`.

## Build from source

You need Rust (via rustup; `rust-toolchain.toml` pins the version), Visual Studio Build Tools with the C++ x64 workload and Windows SDK, the DirectX Shader Compiler, Node.js 24 with pnpm 11, and NSIS for the installer.

```powershell
.\scripts\check.ps1            # build and test the runtime and the launcher
.\scripts\build-release.ps1    # godfather.exe, the launcher, shaders, ZIP and installer in dist\
```

Add `-AllowDirty` to package uncommitted changes, or `-SkipInstaller` for the portable build only.

## Star history

<a href="https://star-history.com/#sidrxd/godfather&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=sidrxd/godfather&type=Date&theme=dark">
    <img alt="Star history of sidrxd/godfather" src="https://api.star-history.com/svg?repos=sidrxd/godfather&type=Date">
  </picture>
</a>

## License and credits

GPL-3.0-or-later; see [LICENSE](LICENSE). If you publish a binary, publish the complete matching source with it ([GPLv3 section 6](https://www.gnu.org/licenses/gpl-3.0.html#section6)). Third-party code keeps its own notices.

GODFATHER is built on the work of:

- **skuza** and contributors: the v0.6.3 code base this build starts from.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors: the original Xbox Series compatibility layer.
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors: reference for the title's behaviour.
- **[larp (CNF build)](https://github.com/roystonfernz21/CNF-larp-GTA-6)** and contributors: the source base the project grew from.
- **[Community Enhanced larp](https://github.com/gamingwithhomie/larp)** and contributors: correctness, stability, performance and screen-effect fixes.
- **[larpcity/larp](https://github.com/larpcity/larp)** contributors: many CPU, GPU, ray tracing and shader improvements.
- **[Darner](https://git.gtahub.st/TrustNo1/Darner)** by TrustNo1 and contributors: keyboard and mouse bindings, mouse look, map and menu hooks, and screen-effect toggles (by way of VIda and ZiZc3's VI-Patch).
- **CNF-Mouse-Keyboard** and **Night6767/NativeKeyboardandMouse**: keyboard and mouse controls.
- **[VI-Ultrawide](https://github.com/outcome/VI-Ultrawide)** by outcome: ultrawide and any-resolution support (`crates/godfather-ultrawide`).
- **[Universal MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker)** by dashdogy: DLSS Frame Generation on RTX 20/30/40, downloaded on demand.
- **[OceanDrive](https://oceanport.site/SpaYco/OceanDrive)** by SpaYco and contributors: async pipeline compilation, the Series S upscaler fallback and the NVIDIA shader-heap profile.
- **GIMZZY**: audio crackling fixes, RAM and VRAM leak fixes, and GPU overlap improvements.
- **[Tequila](https://github.com/recompdev/tequila)** by recompdev: scheduling, pipeline retention and long-frame diagnostics.
- **DropItLikeItsHot** (RicerBoy), **MiniXS** (Androtim) and **Boxon** (CaullenOmdahl): descriptor, memory-watch and frame-pacing fixes.

Release notes: [releases](https://github.com/sidrxd/godfather/releases).
