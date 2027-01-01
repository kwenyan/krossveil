# Krossveil

**Krossveil** — a lightweight, frameless crosshair overlay for Windows that draws **only over the game window you
choose**. Written from scratch in **Rust** with **zero external crates**: the entire interface, software renderer,
config system and overlay are built directly on the raw Win32 API (plain `extern "system"` FFI bindings).

> **Support the project:** all programs stay free, and any support goes toward my development in this field.
> You can support me on Boosty: **https://boosty.to/kwenyan**

![Krossveil main window — Shape page](docs/screenshot-main.png)
![Krossveil main window — Effects page](docs/screenshot-effects.png)
![Krossveil main window — Pixels editor](docs/screenshot-pixels.png)
![Krossveil settings](docs/screenshot-settings.png)

## Table of contents

- [Overview](#overview)
- [Features](#features)
  - [Crosshair geometry and colour](#crosshair-geometry-and-colour)
  - [Pixel crosshair editor](#pixel-crosshair-editor)
  - [Per-process binding](#per-process-binding)
  - [Live preview and scenes](#live-preview-and-scenes)
  - [Presets](#presets)
  - [Appearance studio](#appearance-studio)
  - [Settings](#settings)
  - [Tray, hotkeys and behaviour](#tray-hotkeys-and-behaviour)
  - [Interface languages](#interface-languages)
- [Look and feel](#look-and-feel)
- [How it works](#how-it-works)
- [Hotkeys](#hotkeys)
- [Where settings are stored](#where-settings-are-stored)
- [Build from source](#build-from-source)
- [Support and contact](#support-and-contact)
- [Disclaimer](#disclaimer)

## Overview

Krossveil is a small Windows utility for players who want their own crosshair instead of the one a game gives
them. Pick the process you want, tune the shape, size and colour of the reticle, and the overlay appears on top of
**that process's active window only**.

The program is a single native executable (under 1 MB in release mode):

- **Language:** Rust (edition 2021)
- **Dependencies:** none — no crates, no runtime, no installer, no .NET/Electron
- **Platform:** Windows 10 / 11 (x64)
- **Rendering:** layered click-through overlay window (`UpdateLayeredWindow`), per-pixel alpha
- **Privacy:** works fully offline, has no network features and sends no telemetry

## Features

### Crosshair geometry and colour

The main **Crosshair** tab gives full control over the reticle:

The **Crosshair** tab is split into three sub-pages — **Shape**, **Effects** and **Pixels** — with a **Reset
settings** button always at hand.

- **7 shapes:** classic cross, diagonal cross (X), T-shape, a shape without arms (dot / circle only), **corner
  brackets**, **diamond** and **Custom** (your own pixel-art reticle, see below).
- **13 sliders across the Shape, Effects and Pixels pages:**
  - **Shape:** arm length X (horizontal arms), arm length Y (vertical arms), gap between the arms and the centre,
    thickness, rotation angle (0–180°), dot radius, circle radius.
  - **Effects:** opacity, outline thickness, horizontal offset, vertical offset, soft outer glow radius, drop
    shadow offset.
  - **Pixels:** cell size (thickness) and rotation of the pixel reticle.
  - Every value is shown next to its track (`px`, `°`, `%`, signed offsets like `-24 px` / `+16 px`).
- **Independent horizontal and vertical arms** let you build asymmetric crosshairs, T-shapes, elongated crosses and
  custom proportions; the diamond and corner shapes use both lengths as their half-diagonals / corner arms.
- **3 toggles:** centre dot, circle, and crosshair visibility.
- **Colour picker** with live preview:
  - saturation/value square and hue strip;
  - HEX input and separate R / G / B fields;
  - **16 saved custom colour cells** (shared with the theme picker), right-click a cell to clear it;
  - save the current colour into one of the cells.
- **Effects** are composited per pixel in the same pass: soft outer glow in the crosshair colour, a black
  anti-aliased outline around any shape, and a translucent drop shadow (both the glow and the shadow can be set to
  zero to turn them off). They work on top of the overlay, in the mini-preview and in the large preview window.
- Offsets move the finished reticle relative to the centre of the bound window/monitor, so you can align it with a
  game's own crosshair or a scope.
- Changes are applied immediately and saved automatically.

### Pixel crosshair editor

The **Pixels** sub-page turns the reticle into a paint-by-pixels grid, so you can draw any crosshair shape yourself:

- **15 × 15 grid** — click or drag across cells to paint; each cell can be empty, filled with the main crosshair
  colour, or filled with a white accent.
- **Tools:** Pen (main colour), White (accent), Eraser and Rotate 90° clockwise.
- **Right-click drag** erases cells at any time, regardless of the selected tool.
- **Mirror X** toggle mirrors every stroke to the opposite side for perfectly symmetric reticles.
- **6 ready templates:** Cross, X, T, Circle, Diamond and Corners — one click replaces the grid with a classic
  shape that you can then tweak by hand.
- **Cell size** and **Rotation** sliders scale and rotate the finished pixel reticle.
- **Colour button** opens the colour picker; the main colour, opacity, outline, glow, shadow and offsets from the
  other pages all apply to pixel crosshairs as well. Dot and circle radii are ignored in pixel mode.
- Picking the **Custom** shape in the top selector keeps your pixel drawing active; the drawing is saved in the
  config and in presets.

### Per-process binding

- Choose a running process from the window/process list, or refresh the list with one click.
- The target is stored as the **full executable path** (not just the window title), so the overlay reliably finds
  the same game after a restart.
- The reticle is visible **only while the bound process is in the foreground**; switch to another app or desktop and
  it disappears, switch back and it returns. It never draws over Windows or other programs.
- If the process is not running, it is still shown in the list as "not running" so the binding is preserved.
- Optional **"Monitor under cursor"** mode draws the reticle on the display where the mouse pointer currently is.

### Live preview and scenes

- The preview area shows the actual crosshair over a test scene, updating as you move sliders or type values.
- **6 preview scenes:** Meadow, Forest, Desert, Night, Interface and **Your background** (uses your own image if one
  is selected in Appearance).
- Click the preview to cycle scenes.

### Presets

- **Save the current crosshair as a named preset** (an automatic name is suggested if you leave the field empty).
- Saved presets are shown as a scrollable list (8 visible at a time, mouse wheel supported) with:
  - a thumbnail of the reticle;
  - its name and a summary line (shape, arm length, rotation, colour);
  - **Take** to apply the preset to the current crosshair;
  - **Delete** to remove it.
- A preset stores the complete reticle setup: shape, both arm lengths, gap, thickness, dot, circle, rotation,
  colour, opacity, outline, offsets, glow, shadow and the pixel grid of a custom reticle.
- Presets are stored separately from the main config and survive restarts; presets from older versions are loaded
  with sensible defaults for the new fields.

### Appearance studio

The **Appearance** tab lets you restyle the app itself:

- **Colour palette card** with the same inline colour picker (SV square, hue strip, HEX and RGB fields, 2 × 8 saved
  cells, save button). The entire dark UI palette — backgrounds, cards, borders, accents, glows, gradients and hover
  states — is re-derived from this single base colour in real time. The default is emerald `#00FF80`; the theme is
  saved in the config.
- **App background image:** choose any image to be used as the settings-window background (cover-fit, original
  colours), or remove it to return to the generated dark gradient.
- **App icon:** choose a custom image; it is converted to a multi-resolution `.ico` (16–256 px) and applied to the
  window, taskbar and shortcut, or reset to the standard Krossveil icon.
- **Reset appearance** to return all visual customisation to defaults.
- **Create shortcut** to make a desktop shortcut for the app.

### Settings

The **Settings** tab contains:

- **Autostart with Windows** — adds/removes the app in the current user's startup
  (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).
- **Start minimized to tray** — launch without showing the window; hotkeys still work while waiting in the tray.
- **Discord contact** — shows the handle `kwenyan` with a one-click **Copy** button.
- **Interface language** — 18 languages, applied instantly without restart.
- **Support the developer** — opens the Boosty page in the default browser.

Everything is saved automatically, with no "Apply" button needed.

### Tray, hotkeys and behaviour

- **System tray icon** with a localized menu:
  - Settings (F9)
  - Crosshair visible (F8)
  - Monitor under cursor
  - Exit
- **Global hotkeys** work system-wide even when the window is minimised to the tray.
- Frameless custom-drawn dark window with a hover-animated icon sidebar, smooth tab indicator, custom title area
  and minimise/close buttons.
- DPI-aware, multi-monitor friendly (the tray option lets the crosshair follow the active monitor).
- UI text is rendered white over the dark artwork, with a cached content layer for smooth 60 fps interaction.

### Interface languages

The full interface, picker, process status, tray menu, window title and tooltip are translated into:

Русский · English · 简体中文 · Español · हिन्दी · العربية · Français · Deutsch · Português · 日本語 · 한국어 ·
Italiano · Türkçe · Українська · Polski · Bahasa Indonesia · Nederlands · Tiếng Việt

The chosen language is stored in `config.ini` as a short language code (`lang=ru`, `lang=en`, …). Russian is the
source language; missing entries fall back to the source string.

## Look and feel

Krossveil ships with a complete default look and needs no external image files:

- **Standard icon:** a custom crosshair emblem on a dark rounded tile with an emerald-to-cyan gradient ring,
  embedded as a multi-resolution `.ico` (16, 24, 32, 48, 64, 128, 256 px) used by the executable, window, taskbar
  and desktop shortcut.
- **Standard background:** a deep dark emerald gradient with a soft accent glow, generated in code and recoloured
  automatically from the active theme colour.
- **Standard theme:** emerald `#00FF80` as the base accent, derived into a full dark palette.
- You can replace the background and icon with your own images in Appearance at any time — and remove them again to
  return to the standard look.

![Krossveil appearance studio](docs/screenshot-appearance.png)

## How it works

- **Overlay:** a transparent, click-through, always-on-top layered window (`WS_EX_LAYERED | WS_EX_TRANSPARENT`) is
  sized to the target monitor and painted with `UpdateLayeredWindow` using a premultiplied ARGB DIB. It is
  displayed only when the foreground window belongs to the bound process and the crosshair is enabled.
- **Reticle rasteriser:** every slider change rebuilds the crosshair from signed-distance fields on the CPU
  (shapes, rounded caps, outline, radial glow falloff and a shifted shadow silhouette) into a premultiplied
  BGRA bitmap, which is uploaded to both the overlay and the preview. In pixel mode the 15 × 15 grid is rasterised
  as square cells in the main and accent colours with the same glow, outline and shadow passes. The preview
  automatically scales the reticle down to fit its panel while preserving proportions and effects.
- **UI:** the settings window is a normal Win32 window with a custom non-client area and a fully custom-drawn client
  area (software rasteriser using GDI DIB sections). Fonts are created once at start-up; hover and drag states are
  tracked with a message loop and `TrackMouseEvent`.
- **Hotkeys:** `F8` (show/hide crosshair) and `F9` (open settings) are registered with `RegisterHotKey`.
- **No game interaction:** the app never injects code, never reads or writes another process's memory, never
  hooks DirectX/OpenGL/Vulkan and never simulates input. It only asks Windows which window is in the foreground and
  draws its own overlay window above it.
- **No dependencies:** drawing, colour conversion, image loading and scaling (via the system GDI+), `.ico` writing,
  config parsing and all 18 language tables are implemented inside the project; the binary only links standard
  Windows system DLLs (`user32`, `gdi32`, `shell32`, `comdlg32`, `comctl32`, `dwmapi`, `advapi32`, `ole32`,
  `gdiplus`, `winmm`, `kernel32`).

## Hotkeys

| Key | Action |
| --- | --- |
| `F8` | Show / hide the crosshair |
| `F9` | Open the settings window |

Hotkeys are global (registered system-wide) and continue to work when the app is minimized to the tray.

## Where settings are stored

| File | Purpose |
| --- | --- |
| `%APPDATA%\Krossveil\config.ini` | All settings: crosshair shape, horizontal/vertical arm lengths, gap, thickness, dot, circle, rotation, colour, opacity, outline, offsets, glow, shadow, pixel grid (`pixel_data`), visibility, target process, custom background/icon paths, theme colour, saved custom colours, autostart/start-minimized flags, interface language |
| `%APPDATA%\Krossveil\presets.ini` | Named crosshair presets |
| `%LOCALAPPDATA%\Krossveil\bin\` | Local working copy of the executable used for fast relaunch and custom icon support |

The config is a plain text `key=value` file and is written automatically whenever a setting changes. The pixel
grid is stored in `pixel_data` as a 225-character string (`0` empty, `1` main colour, `2` white accent, row by
row from the top-left cell).

## Build from source

Requirements:

- Windows 10/11
- Rust toolchain (stable) with the MSVC target and linker (Visual Studio Build Tools or the full Visual Studio)
- No additional libraries or crates — `Cargo.toml` has an empty dependency list

```powershell
git clone https://github.com/kwenyan/krossveil.git
cd krossveil
cargo build --release
```

The executable is produced at `target\release\krossveil.exe` (under 1 MB). Run it directly — no installation is
needed. The app stores its settings in `%APPDATA%\Krossveil\`.

## Support and contact

This project is free and will stay free. If you find Krossveil useful and want to help it grow, any support is
greatly appreciated — it goes toward further development in this field:

- **Boosty:** https://boosty.to/kwenyan
- **Discord:** `kwenyan`
- **GitHub:** https://github.com/kwenyan

You can also press the **Support** button inside the app's Settings tab — it opens the same Boosty page.

## Disclaimer

Krossveil is a purely visual desktop overlay. It does not read game memory, inject into processes, bypass
anti-cheat systems or automate input. Use it responsibly and make sure external crosshair overlays are allowed by
the rules of the games and services you play.
