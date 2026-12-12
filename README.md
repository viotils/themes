# Viotils Themes

Rust-first monorepo for desktop themes and theme tooling. COSMIC is the first supported target.

## Layout

```text
themes/minimal-violet/     Minimal Violet sources, generated bundles, preview
tools/cosmic-theme-forge/  Rust CLI for building, validating, packaging, and installing themes
```

## Minimal Violet

A restrained dark/light COSMIC theme with low-noise surfaces, subtle geometry, gradient backgrounds, and a soft violet accent.

- Dark accent: `#A78BFA`
- Light accent: `#6D5BD0`

![Minimal Violet preview](themes/minimal-violet/assets/preview.svg)

## Build and validate

Requires Rust 1.95 or newer.

```sh
cargo run -p cosmic-theme-forge -- build
cargo run -p cosmic-theme-forge -- validate
```

Build output:

```text
dist/minimal-violet-dark-0.1.0.zip
dist/minimal-violet-light-0.1.0.zip
dist/SHA256SUMS
```

The zip files can be imported from COSMIC Settings.

## Release

Tags use per-theme versions, for example `minimal-violet-v0.1.0`. Tag builds attach the zip archives and `SHA256SUMS` to a GitHub Release.

## Install locally

```sh
# install only
cargo run -p cosmic-theme-forge -- install

# install and apply the complete opinionated configuration
cargo run -p cosmic-theme-forge -- install --activate
```

The installer works in the current user's configuration and creates `.backup-*` copies when replacing existing files.

COSMIC treats gaps, density, frosted behavior, and active-window hints as interface preferences. Importing the zip archives does not override them; `--activate` does, including `gaps: (0, 4)` and `active_hint: 1`.

## License

Theme configuration structure is derived from System76's COSMIC theme bundles. This repository is distributed under GPLv3. See [LICENSE](LICENSE) and [NOTICE](NOTICE). Original preview artwork is CC0.
