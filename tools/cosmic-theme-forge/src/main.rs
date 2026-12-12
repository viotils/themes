mod build;
mod install;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "cosmic-theme-forge",
    version,
    about = "Build, package, validate, and install COSMIC theme bundles"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Compile theme builders and produce local bundles plus distributable zip archives.
    Build {
        /// Theme directory containing src/*.builder.ron and src/*.background.ron.
        #[arg(long, default_value = "themes/minimal-violet")]
        theme_dir: PathBuf,

        /// Directory where distributable zip archives are written.
        #[arg(long, default_value = "dist")]
        dist_dir: PathBuf,
    },

    /// Install the theme bundles into the current user's COSMIC configuration.
    Install {
        /// Theme directory containing src/*.builder.ron and src/*.background.ron.
        #[arg(long, default_value = "themes/minimal-violet")]
        theme_dir: PathBuf,

        /// Also apply the dark and light looks to the live COSMIC configuration.
        #[arg(long)]
        activate: bool,
    },

    /// Remove installed Minimal Violet bundle configuration for the current user.
    Uninstall {
        /// Confirm removal. Required because this deletes user configuration.
        #[arg(long)]
        yes: bool,
    },

    /// Validate source RON files and already-built zip archives.
    Validate {
        /// Theme directory containing src/*.builder.ron and src/*.background.ron.
        #[arg(long, default_value = "themes/minimal-violet")]
        theme_dir: PathBuf,

        /// Directory containing distributable zip archives.
        #[arg(long, default_value = "dist")]
        dist_dir: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Build {
            theme_dir,
            dist_dir,
        } => {
            let built = build::build_all(&theme_dir, &dist_dir)?;
            for theme in &built {
                println!("built {} -> {}", theme.slug, theme.archive_path.display());
            }
            println!("wrote {}", dist_dir.join("SHA256SUMS").display());
        }
        Command::Install {
            theme_dir,
            activate,
        } => {
            install::install(&theme_dir, activate)?;
            println!("installed Minimal Violet theme bundles");
            if activate {
                println!("activated dark and light looks");
            } else {
                println!("open COSMIC Settings → Appearance to activate them");
            }
        }
        Command::Uninstall { yes } => {
            install::uninstall(yes)?;
            println!("removed Minimal Violet theme bundles");
        }
        Command::Validate {
            theme_dir,
            dist_dir,
        } => {
            build::validate_all(&theme_dir, &dist_dir)?;
            println!("validation passed");
        }
    }

    Ok(())
}
