use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use cosmic_config::{Config, ConfigSet, CosmicConfigEntry};
use cosmic_theme::{
    DARK_THEME_BUILDER_ID, DARK_THEME_ID, LIGHT_THEME_BUILDER_ID, LIGHT_THEME_ID, Theme,
    ThemeBuilder,
};

use crate::build::{self, BuiltTheme, ModeSpec};

pub fn install(theme_dir: &Path, activate: bool) -> Result<()> {
    let dist_dir = Path::new("dist");
    let built = build::build_all(theme_dir, dist_dir)?;
    let cosmic_dir = user_cosmic_dir()?;
    fs::create_dir_all(&cosmic_dir)
        .with_context(|| format!("cannot create {}", cosmic_dir.display()))?;

    copy_bundles(&theme_dir.join("bundle"), &cosmic_dir)?;

    if activate {
        for theme in &built {
            activate_theme(theme)?;
        }
    }

    Ok(())
}

fn copy_bundles(bundle_dir: &Path, cosmic_dir: &Path) -> Result<()> {
    for entry in
        fs::read_dir(bundle_dir).with_context(|| format!("cannot read {}", bundle_dir.display()))?
    {
        let entry = entry?;
        let source = entry.path();
        if !source.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let target = cosmic_dir.join(&name);
        if target.exists() {
            if directories_equal(&source, &target)? {
                continue;
            }
            let backup = backup_path(&target);
            copy_dir_recursive(&target, &backup).with_context(|| {
                format!(
                    "cannot back up {} to {}",
                    target.display(),
                    backup.display()
                )
            })?;
            fs::remove_dir_all(&target)
                .with_context(|| format!("cannot replace {}", target.display()))?;
        }
        copy_dir_recursive(&source, &target).with_context(|| {
            format!(
                "cannot install {} to {}",
                source.display(),
                target.display()
            )
        })?;
    }
    Ok(())
}

fn activate_theme(theme: &BuiltTheme) -> Result<()> {
    let spec = theme.spec;
    let (theme_id, builder_id, background_id) = live_ids(spec);

    backup_live_config(theme_id)?;
    backup_live_config(builder_id)?;
    backup_live_config(background_id)?;

    let parsed_theme: Theme = ron::from_str(&theme.theme_ron).context("invalid derived theme")?;
    let parsed_builder: ThemeBuilder =
        ron::from_str(&theme.builder_ron).context("invalid theme builder")?;
    let background: cosmic_bg_config::Entry =
        ron::from_str(&theme.background_ron).context("invalid theme background")?;

    let theme_config =
        Config::new(theme_id, 2).with_context(|| format!("cannot open live config {theme_id}"))?;
    parsed_theme
        .write_entry(&theme_config)
        .with_context(|| format!("cannot write live config {theme_id}"))?;

    let builder_config = Config::new(builder_id, 2)
        .with_context(|| format!("cannot open live config {builder_id}"))?;
    parsed_builder
        .write_entry(&builder_config)
        .with_context(|| format!("cannot write live config {builder_id}"))?;

    let background_config = Config::new(background_id, 1)
        .with_context(|| format!("cannot open live config {background_id}"))?;
    background_config
        .set(cosmic_bg_config::DEFAULT_BACKGROUND, &background)
        .with_context(|| format!("cannot write background for {background_id}"))?;
    background_config
        .set(cosmic_bg_config::SAME_ON_ALL, true)
        .with_context(|| format!("cannot write background mode for {background_id}"))?;

    Ok(())
}

fn live_ids(spec: ModeSpec) -> (&'static str, &'static str, &'static str) {
    match spec.mode {
        "dark" => (
            DARK_THEME_ID,
            DARK_THEME_BUILDER_ID,
            "com.system76.CosmicBackground.Dark",
        ),
        "light" => (
            LIGHT_THEME_ID,
            LIGHT_THEME_BUILDER_ID,
            "com.system76.CosmicBackground.Light",
        ),
        _ => unreachable!("unknown theme mode"),
    }
}

pub fn uninstall(confirmed: bool) -> Result<()> {
    if !confirmed {
        bail!("refusing to remove configuration without --yes");
    }

    let cosmic_dir = user_cosmic_dir()?;
    for spec in build::modes() {
        let base_id = spec.base_id();
        for suffix in ["Theme", "Builder", "Background", "Package"] {
            let path = cosmic_dir.join(format!("{base_id}.{suffix}"));
            if path.exists() {
                fs::remove_dir_all(&path)
                    .with_context(|| format!("cannot remove {}", path.display()))?;
            }
        }
    }
    Ok(())
}

fn backup_live_config(id: &str) -> Result<()> {
    let path = user_cosmic_dir()?.join(id);
    if !path.exists() {
        return Ok(());
    }
    let backup = backup_path(&path);
    if backup.exists() {
        return Ok(());
    }
    copy_dir_recursive(&path, &backup)
        .with_context(|| format!("cannot back up {} to {}", path.display(), backup.display()))
}

fn backup_path(path: &Path) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config");
    path.with_file_name(format!("{name}.backup-{timestamp}"))
}

fn user_cosmic_dir() -> Result<PathBuf> {
    if let Some(config_home) = std::env::var_os("XDG_CONFIG_HOME") {
        return Ok(PathBuf::from(config_home).join("cosmic"));
    }
    let home = std::env::var_os("HOME").context("HOME is not set")?;
    Ok(PathBuf::from(home).join(".config").join("cosmic"))
}

fn copy_dir_recursive(source: &Path, target: &Path) -> Result<()> {
    if target.exists() {
        fs::remove_dir_all(target)
            .with_context(|| format!("cannot replace {}", target.display()))?;
    }
    fs::create_dir_all(target).with_context(|| format!("cannot create {}", target.display()))?;
    for entry in
        fs::read_dir(source).with_context(|| format!("cannot read {}", source.display()))?
    {
        let entry = entry?;
        let source_path = entry.path();
        let target_path = target.join(entry.file_name());
        if source_path.is_dir() {
            copy_dir_recursive(&source_path, &target_path)?;
        } else {
            fs::copy(&source_path, &target_path).with_context(|| {
                format!(
                    "cannot copy {} to {}",
                    source_path.display(),
                    target_path.display()
                )
            })?;
        }
    }
    Ok(())
}

fn directories_equal(left: &Path, right: &Path) -> Result<bool> {
    let mut left_entries = sorted_entries(left)?;
    let mut right_entries = sorted_entries(right)?;
    left_entries.sort();
    right_entries.sort();
    if left_entries != right_entries {
        return Ok(false);
    }
    for name in left_entries {
        let left_path = left.join(&name);
        let right_path = right.join(&name);
        if left_path.is_dir() != right_path.is_dir() {
            return Ok(false);
        }
        if left_path.is_dir() {
            if !directories_equal(&left_path, &right_path)? {
                return Ok(false);
            }
        } else if fs::read(&left_path)? != fs::read(&right_path)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn sorted_entries(path: &Path) -> Result<Vec<String>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(path).with_context(|| format!("cannot read {}", path.display()))? {
        let entry = entry?;
        entries.push(entry.file_name().to_string_lossy().into_owned());
    }
    entries.sort();
    Ok(entries)
}
