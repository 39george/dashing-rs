use clap::{Parser, Subcommand};

mod config;
mod docset;
mod indexer;
mod selectors;

use crate::indexer::build_index;
use crate::selectors::decode_selectors;

#[derive(Parser)]
#[command(name = "mdbook-docset")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init {
        #[arg(short, long)]
        config: Option<String>,
    },
    Build {
        #[arg(short, long)]
        source: Option<String>,
        #[arg(short, long)]
        config: Option<String>,
    },
    Update {
        #[arg(short, long)]
        source: Option<String>,
        #[arg(short, long)]
        config: Option<String>,
    },
    Version,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::Init { config } => config::cmd_init(config)?,
        Commands::Build { source, config } => build_cmd(source, config)?,
        Commands::Update { source, config } => build_cmd(source, config)?,
        Commands::Version => {
            println!("{}", env!("CARGO_PKG_VERSION"));
        }
    }
    Ok(())
}

fn build_cmd(
    source: Option<String>,
    cfg: Option<String>,
) -> anyhow::Result<()> {
    let source = source.unwrap_or_else(|| ".".into());
    let cfg_path = cfg.unwrap_or_else(|| "dashing.json".into());

    let raw = config::load(&cfg_path)?;
    let transforms = decode_selectors(&raw)?;

    let docset_root = docset::create_structure(&raw)?;
    let conn = docset::open_db(&raw)?;
    build_index(&source, &docset_root, &raw, &transforms, &conn)?;
    Ok(())
}
