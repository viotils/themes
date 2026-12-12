# Viotils

A Rust-first monorepo for native applications, desktop tooling, and design systems.

Viotils is an independent project brand rather than a COSMIC-only workspace. COSMIC is its first desktop target. The brand carries the violet accent forward without tying the repository to one platform or one kind of software.

The first project is **Minimal Violet**: a restrained dark/light COSMIC theme with low-noise surfaces, subtle geometry, and a soft violet accent.

## Layout

```text
apps/                         Native applications (future work)
themes/minimal-violet/        Theme source files, generated bundles, preview assets
tools/cosmic-theme-forge/     Rust CLI for building, validating, packaging, and installing COSMIC themes
```

## Minimal Violet

Minimal Violet is designed around:

- very low visual noise;
- restrained, consistent geometry;
- opaque surfaces by default;
- a soft violet accent: `#A78BFA` in dark mode and `#6D5BD0` in light mode;
- gentle built-in gradient backgrounds, with no downloaded wallpaper assets.

![Minimal Violet preview](themes/minimal-violet/assets/preview.svg)

## Build

Requires a stable Rust toolchain. The workspace currently uses Rust 1.95 or newer.

```sh
cargo run -p cosmic-theme-forge -- build
```

This produces:

```text
dist/minimal-violet-dark-0.1.0.zip
dist/minimal-violet-light-0.1.0.zip
```

The zip files use the COSMIC theme-bundle archive format and can be imported from COSMIC Settings.

## Validate

```sh
cargo run -p cosmic-theme-forge -- validate
```

Validation parses the theme builders with `cosmic-theme`, compiles them into full themes, parses backgrounds with `cosmic-bg-config`, round-trips the generated themes through the RON parser, and checks the archive structure.

## Install locally

Install only the theme bundles:

```sh
cargo run -p cosmic-theme-forge -- install
```

Install and immediately apply both the dark and light variants:

```sh
cargo run -p cosmic-theme-forge -- install --activate
```

The installer works in the current user's configuration; no root access is required. When replacing an existing generated bundle or live configuration, a `.backup-*` copy is created next to it.

After activation, switch between dark and light mode in COSMIC Settings as usual. Some running COSMIC components may need a restart or a new login session before every visual detail is refreshed.

## Release workflow

Tags matching `v*` build and validate the theme in CI, then attach the generated zip archives to a GitHub Release.

Suggested first release:

```sh
git tag v0.1.0
git push origin main --tags
```

## Attribution and license

Theme configuration structure is derived from System76's COSMIC theme bundles. The derived configuration and this repository are distributed under the GNU General Public License v3.0. See [LICENSE](LICENSE).

Original preview artwork in this repository is dedicated to the public domain under CC0.

Note: COSMIC treats gaps, density, frosted behavior, and active-window hints as interface preferences rather than portable theme colors. Importing the zip archives through COSMIC Settings therefore respects your existing interface preferences. The repository's `--activate` path is intentionally more opinionated and applies the complete Minimal Violet configuration, including `gaps: (0, 4)` and `active_hint: 1`.
