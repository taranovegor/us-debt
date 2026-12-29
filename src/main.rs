mod picture;
mod schedule;
mod telegram;
mod treasury;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};

use telegram::{Bot, StickerSet};

/// Without a limit, a stalled connection would block the daily schedule forever.
const HTTP_TIMEOUT: Duration = Duration::from_secs(60);

/// Draws the current US debt on a TV news frame and publishes it to Telegram.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Save the picture to a PNG file
    Render {
        output: PathBuf,
        /// Whole dollars to draw instead of the current debt
        #[arg(long)]
        amount: Option<u64>,
    },
    /// Create the Telegram sticker set with the current debt
    CreateStickerSet(TelegramArgs),
    /// Replace the sticker in the existing Telegram sticker set
    PublishSticker(TelegramArgs),
    /// Replace the sticker every day at 05:00 UTC, until stopped
    Schedule(TelegramArgs),
}

#[derive(Args)]
struct TelegramArgs {
    #[arg(long, env = "TELEGRAM_BOT_TOKEN", hide_env_values = true)]
    bot_token: String,
    /// Telegram user who owns the sticker set
    #[arg(long, env = "TELEGRAM_USER_ID")]
    user_id: i64,
    /// Sticker set name, must end with _by_<bot username>
    #[arg(long, env = "TELEGRAM_STICKER_SET")]
    sticker_set: String,
}

impl TelegramArgs {
    fn into_sticker_set(self) -> StickerSet {
        StickerSet::new(Bot::new(&self.bot_token), self.user_id, self.sticker_set)
    }
}

fn main() -> Result<()> {
    match dotenvy::dotenv() {
        Err(error) if !error.not_found() => return Err(error).context("cannot load .env"),
        _ => {}
    }

    match Cli::parse().command {
        Command::Render { output, amount } => {
            let amount = amount.map_or_else(treasury::fetch_current_debt, Ok)?;
            picture::render(amount)?
                .save(&output)
                .with_context(|| format!("cannot save {}", output.display()))
        }
        Command::CreateStickerSet(args) => {
            args.into_sticker_set().create(&render_current_sticker()?)
        }
        Command::PublishSticker(args) => publish_sticker(&args.into_sticker_set()),
        Command::Schedule(args) => {
            let sticker_set = args.into_sticker_set();
            schedule::run_daily(|| publish_sticker(&sticker_set))
        }
    }
}

fn publish_sticker(sticker_set: &StickerSet) -> Result<()> {
    sticker_set.replace_sticker(&render_current_sticker()?)
}

fn render_current_sticker() -> Result<Vec<u8>> {
    let frame = picture::render(treasury::fetch_current_debt()?)?;
    picture::encode_sticker(&frame)
}
