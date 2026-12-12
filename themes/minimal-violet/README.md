# Minimal Violet

A minimal dark/light theme bundle pair for COSMIC.

## Design tokens

| Token | Dark | Light |
| --- | --- | --- |
| Accent | `#A78BFA` | `#6D5BD0` |
| Background | `#111116` | `#E8E8ED` |
| Primary container | `#191920` | `#F3F3F6` |
| Secondary container | `#22222A` | `#FFFFFF` |
| Neutral tint | `#6E687F` | `#817C90` |

## Files

- `src/*.builder.ron` — editable high-level theme definitions.
- `src/*.background.ron` — built-in gradient backgrounds.
- `bundle/` — generated local COSMIC bundle tree.
- `../../dist/` — generated importable zip archives after running the Rust build.

Do not hand-edit `bundle/`; regenerate it:

```sh
cargo run -p cosmic-theme-forge -- build
```

## Import without installing the repository tooling

Build or download the zip archives, then open COSMIC Settings and import them from the Appearance / theme bundle UI. The archives are named:

- `minimal-violet-dark-0.1.0.zip`
- `minimal-violet-light-0.1.0.zip`

## Interface preferences

The portable zip format carries the theme, builder, and background. COSMIC intentionally treats density, gaps, frosted behavior, and active hints as user interface preferences. Use the repository installer with `--activate` if you want the complete opinionated setup rather than only the portable look.
