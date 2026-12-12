use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use cosmic_theme::ThemeBuilder;
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

pub const PACKAGE_VERSION: &str = "0.1.0";

const MODES: [ModeSpec; 2] = [
    ModeSpec {
        mode: "dark",
        slug: "minimal-violet-dark",
        name: "Minimal Violet Dark",
        package_id: "io.github.viotils.minimal-violet-dark",
    },
    ModeSpec {
        mode: "light",
        slug: "minimal-violet-light",
        name: "Minimal Violet Light",
        package_id: "io.github.viotils.minimal-violet-light",
    },
];

#[derive(Debug, Clone, Copy)]
pub struct ModeSpec {
    pub mode: &'static str,
    pub slug: &'static str,
    pub name: &'static str,
    pub package_id: &'static str,
}

impl ModeSpec {
    pub fn base_id(&self) -> String {
        format!("com.system76.CosmicThemeBundle.{}", self.slug)
    }
}

pub fn modes() -> &'static [ModeSpec] {
    &MODES
}

#[derive(Debug)]
pub struct BuiltTheme {
    pub spec: ModeSpec,
    pub slug: String,
    pub archive_path: PathBuf,
    pub builder_ron: String,
    pub theme_ron: String,
    pub background_ron: String,
}

pub fn build_all(theme_dir: &Path, dist_dir: &Path) -> Result<Vec<BuiltTheme>> {
    let bundle_dir = theme_dir.join("bundle");
    fs::create_dir_all(&bundle_dir)
        .with_context(|| format!("cannot create {}", bundle_dir.display()))?;
    fs::create_dir_all(dist_dir)
        .with_context(|| format!("cannot create {}", dist_dir.display()))?;

    // Remove only files owned by these generated bundles. This keeps unrelated user files intact.
    for spec in modes() {
        let base_id = spec.base_id();
        for suffix in ["Theme", "Builder", "Background", "Package"] {
            let path = bundle_dir.join(format!("{base_id}.{suffix}"));
            if path.exists() {
                fs::remove_dir_all(&path)
                    .with_context(|| format!("cannot refresh {}", path.display()))?;
            }
        }
    }

    let mut built = Vec::new();
    for spec in modes().iter().copied() {
        built.push(build_one(spec, theme_dir, dist_dir, &bundle_dir)?);
    }
    write_checksums(dist_dir, &built)?;
    Ok(built)
}

fn build_one(
    spec: ModeSpec,
    theme_dir: &Path,
    dist_dir: &Path,
    bundle_dir: &Path,
) -> Result<BuiltTheme> {
    let builder_path = theme_dir
        .join("src")
        .join(format!("{}.builder.ron", spec.mode));
    let background_path = theme_dir
        .join("src")
        .join(format!("{}.background.ron", spec.mode));

    let builder_ron = fs::read_to_string(&builder_path)
        .with_context(|| format!("cannot read {}", builder_path.display()))?;
    let builder: ThemeBuilder = ron::from_str(&builder_ron)
        .with_context(|| format!("invalid ThemeBuilder RON in {}", builder_path.display()))?;
    let theme = builder.build();
    let theme_ron = ron::ser::to_string_pretty(&theme, ron::ser::PrettyConfig::default())
        .context("cannot serialize derived COSMIC theme")?
        + "\n";

    // Validate the background against the real cosmic-bg config model.
    let background_ron = fs::read_to_string(&background_path)
        .with_context(|| format!("cannot read {}", background_path.display()))?;
    let _background: cosmic_bg_config::Entry =
        ron::from_str(&background_ron).with_context(|| {
            format!(
                "invalid COSMIC background RON in {}",
                background_path.display()
            )
        })?;

    let base_id = spec.base_id();
    write_part(
        bundle_dir,
        &base_id,
        "Builder",
        "v2",
        builder_ron.as_bytes(),
    )?;
    write_part(bundle_dir, &base_id, "Theme", "v2", theme_ron.as_bytes())?;
    write_part(
        bundle_dir,
        &base_id,
        "Background",
        "v1",
        background_ron.as_bytes(),
    )?;

    let package_dir = bundle_dir.join(format!("{base_id}.Package")).join("v1");
    fs::create_dir_all(&package_dir)
        .with_context(|| format!("cannot create {}", package_dir.display()))?;
    fs::write(
        package_dir.join("package_id"),
        format!("\"{}\"\n", spec.package_id),
    )?;
    fs::write(
        package_dir.join("version"),
        format!("\"{PACKAGE_VERSION}\"\n"),
    )?;

    let archive_path = dist_dir.join(format!("{}-{PACKAGE_VERSION}.zip", spec.slug));
    write_archive(
        spec,
        &base_id,
        &archive_path,
        &builder_ron,
        &theme_ron,
        &background_ron,
    )?;

    Ok(BuiltTheme {
        spec,
        slug: spec.slug.to_owned(),
        archive_path,
        builder_ron,
        theme_ron,
        background_ron,
    })
}

fn write_checksums(dist_dir: &Path, built: &[BuiltTheme]) -> Result<()> {
    let mut contents = String::new();
    for theme in built {
        let file_name = theme
            .archive_path
            .file_name()
            .and_then(|name| name.to_str())
            .context("archive path has no valid UTF-8 file name")?;
        let bytes = fs::read(&theme.archive_path)
            .with_context(|| format!("cannot read {}", theme.archive_path.display()))?;
        contents.push_str(&format!("{}  {file_name}\n", sha256_hex(&bytes)));
    }

    let checksums_path = dist_dir.join("SHA256SUMS");
    fs::write(&checksums_path, contents)
        .with_context(|| format!("cannot write {}", checksums_path.display()))
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn write_part(
    bundle_dir: &Path,
    base_id: &str,
    part: &str,
    version: &str,
    bytes: &[u8],
) -> Result<()> {
    let dir = bundle_dir.join(format!("{base_id}.{part}")).join(version);
    fs::create_dir_all(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
    fs::write(dir.join("base"), bytes)
        .with_context(|| format!("cannot write {}", dir.join("base").display()))
}

fn write_archive(
    spec: ModeSpec,
    base_id: &str,
    archive_path: &Path,
    builder_ron: &str,
    theme_ron: &str,
    background_ron: &str,
) -> Result<()> {
    let file = fs::File::create(archive_path)
        .with_context(|| format!("cannot create {}", archive_path.display()))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(DateTime::default())
        .unix_permissions(0o644);

    zip.start_file(format!("{base_id}.metainfo.xml"), options)?;
    zip.write_all(metainfo(spec).as_bytes())?;

    let configs = [
        (format!("config/cosmic/{base_id}.Theme/v2/base"), theme_ron),
        (
            format!("config/cosmic/{base_id}.Builder/v2/base"),
            builder_ron,
        ),
        (
            format!("config/cosmic/{base_id}.Background/v1/base"),
            background_ron,
        ),
        (
            format!("config/cosmic/{base_id}.Background/v1/same-on-all"),
            "true",
        ),
    ];

    for (path, contents) in configs {
        zip.start_file(path, options)?;
        zip.write_all(contents.as_bytes())?;
    }

    zip.finish()
        .with_context(|| format!("cannot finish {}", archive_path.display()))?;
    Ok(())
}

fn metainfo(spec: ModeSpec) -> String {
    let name = xml_escape(spec.name);
    let package_id = xml_escape(spec.package_id);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<component type="generic">
  <id>{package_id}</id>
  <name>{name}</name>
  <developer id="io.github.viotils">
    <name>Viotils</name>
  </developer>
  <summary>COSMIC theme bundle</summary>
  <description>
    <p>A minimalist COSMIC theme bundle with restrained surfaces and a soft violet accent.</p>
  </description>
  <metadata_license>CC0-1.0</metadata_license>
  <icon type="stock">preferences-other-symbolic</icon>
  <custom>
    <value key="x-cosmic-format">1</value>
    <value key="x-cosmic-version">{PACKAGE_VERSION}</value>
    <value key="x-cosmic-slug">{}</value>
    <value key="x-cosmic-mode">{}</value>
    <value key="x-cosmic-parts">Theme,Builder,Background</value>
    <value key="x-cosmic-assets">[]</value>
  </custom>
</component>
"#,
        spec.slug, spec.mode
    )
}

fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn validate_all(theme_dir: &Path, dist_dir: &Path) -> Result<()> {
    for spec in modes().iter().copied() {
        let builder_path = theme_dir
            .join("src")
            .join(format!("{}.builder.ron", spec.mode));
        let background_path = theme_dir
            .join("src")
            .join(format!("{}.background.ron", spec.mode));

        let builder_ron = fs::read_to_string(&builder_path)
            .with_context(|| format!("cannot read {}", builder_path.display()))?;
        let builder: ThemeBuilder = ron::from_str(&builder_ron)
            .with_context(|| format!("invalid ThemeBuilder RON in {}", builder_path.display()))?;
        let theme = builder.build();
        let theme_ron = ron::ser::to_string_pretty(&theme, ron::ser::PrettyConfig::default())?;
        let _roundtrip: cosmic_theme::Theme = ron::from_str(&theme_ron)
            .context("derived Theme does not round-trip through the RON parser")?;

        let background_ron = fs::read_to_string(&background_path)
            .with_context(|| format!("cannot read {}", background_path.display()))?;
        let _background: cosmic_bg_config::Entry = ron::from_str(&background_ron)
            .with_context(|| format!("invalid background RON in {}", background_path.display()))?;

        let archive_path = dist_dir.join(format!("{}-{PACKAGE_VERSION}.zip", spec.slug));
        validate_archive(spec, &archive_path)?;
    }
    validate_checksums(dist_dir)?;
    Ok(())
}

fn validate_checksums(dist_dir: &Path) -> Result<()> {
    let checksums_path = dist_dir.join("SHA256SUMS");
    ensure!(
        checksums_path.is_file(),
        "missing checksum file {}; run `cargo run -p cosmic-theme-forge -- build` first",
        checksums_path.display()
    );

    let contents = fs::read_to_string(&checksums_path)
        .with_context(|| format!("cannot read {}", checksums_path.display()))?;
    let mut expected = modes()
        .iter()
        .map(|spec| format!("{}-{PACKAGE_VERSION}.zip", spec.slug))
        .collect::<BTreeSet<_>>();

    for (line_index, line) in contents.lines().enumerate() {
        let line_number = line_index + 1;
        let (expected_hash, file_name) = line.split_once("  ").with_context(|| {
            format!(
                "invalid checksum line {line_number} in {}",
                checksums_path.display()
            )
        })?;
        ensure!(
            expected_hash.len() == 64 && expected_hash.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "invalid SHA256 hash on line {line_number} in {}",
            checksums_path.display()
        );
        ensure!(
            expected.remove(file_name),
            "unexpected or duplicate checksum entry {file_name} in {}",
            checksums_path.display()
        );

        let archive_path = dist_dir.join(file_name);
        let bytes = fs::read(&archive_path)
            .with_context(|| format!("cannot read {}", archive_path.display()))?;
        let actual_hash = sha256_hex(&bytes);
        ensure!(
            actual_hash == expected_hash,
            "checksum mismatch for {}",
            archive_path.display()
        );
    }

    ensure!(
        expected.is_empty(),
        "missing checksum entries in {}: {}",
        checksums_path.display(),
        expected.into_iter().collect::<Vec<_>>().join(", ")
    );
    Ok(())
}

fn validate_archive(spec: ModeSpec, archive_path: &Path) -> Result<()> {
    ensure!(
        archive_path.is_file(),
        "missing archive {}; run `cargo run -p cosmic-theme-forge -- build` first",
        archive_path.display()
    );
    let file = fs::File::open(archive_path)
        .with_context(|| format!("cannot open {}", archive_path.display()))?;
    let mut archive = ZipArchive::new(file)
        .with_context(|| format!("invalid zip archive {}", archive_path.display()))?;

    let base_id = spec.base_id();
    let expected = [
        format!("{base_id}.metainfo.xml"),
        format!("config/cosmic/{base_id}.Theme/v2/base"),
        format!("config/cosmic/{base_id}.Builder/v2/base"),
        format!("config/cosmic/{base_id}.Background/v1/base"),
        format!("config/cosmic/{base_id}.Background/v1/same-on-all"),
    ];

    for name in expected {
        if archive.by_name(&name).is_err() {
            bail!(
                "{} does not contain required entry {name}",
                archive_path.display()
            );
        }
    }

    let mut manifest = String::new();
    archive
        .by_name(&format!("{base_id}.metainfo.xml"))?
        .read_to_string(&mut manifest)?;
    for needle in [
        spec.package_id,
        spec.name,
        spec.slug,
        spec.mode,
        "x-cosmic-format",
        "Theme,Builder,Background",
    ] {
        ensure!(
            manifest.contains(needle),
            "manifest in {} does not contain {needle}",
            archive_path.display()
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_dir(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "cosmic-theme-forge-{name}-{}-{nonce}",
            std::process::id()
        ))
    }

    #[test]
    fn archives_are_reproducible_and_contain_expected_entries() {
        let dir = test_dir("archive");
        fs::create_dir_all(&dir).expect("cannot create test directory");
        let spec = modes()[0];
        let base_id = spec.base_id();
        let first = dir.join("first.zip");
        let second = dir.join("second.zip");

        write_archive(spec, &base_id, &first, "builder", "theme", "background")
            .expect("cannot write first archive");
        write_archive(spec, &base_id, &second, "builder", "theme", "background")
            .expect("cannot write second archive");

        assert_eq!(
            fs::read(&first).expect("cannot read first archive"),
            fs::read(&second).expect("cannot read second archive"),
            "archive bytes differ between identical builds"
        );

        let file = fs::File::open(&first).expect("cannot open first archive");
        let mut archive = ZipArchive::new(file).expect("first archive is invalid");
        for entry in [
            format!("{base_id}.metainfo.xml"),
            format!("config/cosmic/{base_id}.Theme/v2/base"),
            format!("config/cosmic/{base_id}.Builder/v2/base"),
            format!("config/cosmic/{base_id}.Background/v1/base"),
            format!("config/cosmic/{base_id}.Background/v1/same-on-all"),
        ] {
            assert!(
                archive.by_name(&entry).is_ok(),
                "archive is missing {entry}"
            );
        }

        fs::remove_dir_all(&dir).expect("cannot remove test directory");
    }

    #[test]
    fn metainfo_contains_release_metadata() {
        let xml = metainfo(modes()[0]);
        assert!(xml.contains("<id>io.github.viotils.minimal-violet-dark</id>"));
        assert!(xml.contains("<name>Viotils</name>"));
        assert!(xml.contains("<value key=\"x-cosmic-version\">0.1.0</value>"));
    }

    #[test]
    fn sha256_hex_uses_standard_encoding() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
