mod last_amount;
mod picture;
mod schedule;
mod telegram;
mod treasury;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use image::RgbImage;

use last_amount::LastAmount;
use telegram::{Bot, Channel, StickerSet};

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
    CreateStickerSet(StickerSetArgs),
    /// Replace the sticker in the existing Telegram sticker set
    PublishSticker(StickerSetArgs),
    /// Post the picture to the Telegram channel
    PublishPicture {
        #[command(flatten)]
        bot: BotArgs,
        /// Channel @name or numeric id
        #[arg(long, env = "TELEGRAM_CHANNEL", allow_hyphen_values = true)]
        channel: String,
    },
    /// Replace the sticker and post the picture every day at 10:00 Europe/Berlin, until stopped
    ///
    /// Skips the days when the debt is the same as in the last run.
    Schedule {
        #[command(flatten)]
        sticker_set: StickerSetArgs,
        /// Channel @name or numeric id. Without it, only the sticker is replaced
        #[arg(long, env = "TELEGRAM_CHANNEL", allow_hyphen_values = true)]
        channel: Option<String>,
        /// File that keeps the last published amount between restarts
        #[arg(long, default_value = "/var/lib/us-debt/last-amount")]
        state_file: PathBuf,
    },
}

#[derive(Args)]
struct BotArgs {
    #[arg(long, env = "TELEGRAM_BOT_TOKEN", hide_env_values = true)]
    bot_token: String,
}

impl BotArgs {
    fn to_bot(&self) -> Bot {
        Bot::new(&self.bot_token)
    }
}

#[derive(Args)]
struct StickerSetArgs {
    #[command(flatten)]
    bot: BotArgs,
    /// Telegram user who owns the sticker set
    #[arg(long, env = "TELEGRAM_USER_ID")]
    user_id: i64,
    /// Sticker set name, must end with _by_<bot username>
    #[arg(long, env = "TELEGRAM_STICKER_SET")]
    sticker_set: String,
}

impl StickerSetArgs {
    fn into_sticker_set(self) -> StickerSet {
        StickerSet::new(self.bot.to_bot(), self.user_id, self.sticker_set)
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
            let sticker = picture::encode_sticker(&render_current_debt()?)?;
            args.into_sticker_set().create(&sticker)
        }
        Command::PublishSticker(args) => {
            publish_sticker(&args.into_sticker_set(), &render_current_debt()?)
        }
        Command::PublishPicture { bot, channel } => publish_picture(
            &Channel::new(bot.to_bot(), channel),
            &render_current_debt()?,
        ),
        Command::Schedule {
            sticker_set,
            channel,
            state_file,
        } => {
            // Docker Compose and .env files pass an unset variable as an empty string.
            let channel = channel
                .filter(|chat_id| !chat_id.is_empty())
                .map(|chat_id| Channel::new(sticker_set.bot.to_bot(), chat_id));
            let sticker_set = sticker_set.into_sticker_set();
            let last_amount = LastAmount::load(state_file)?;
            schedule::run_daily(|| {
                let amount = treasury::fetch_current_debt()?;
                if last_amount.get() == Some(amount) {
                    println!("The debt has not changed, nothing to publish");
                    return Ok(());
                }
                let frame = picture::render(amount)?;
                publish_sticker(&sticker_set, &frame)?;
                // The post goes after the sticker: a retry after a sticker failure would repeat it.
                if let Some(channel) = &channel {
                    publish_picture(channel, &frame)?;
                }
                last_amount.set(amount)
            })
        }
    }
}

fn publish_sticker(sticker_set: &StickerSet, frame: &RgbImage) -> Result<()> {
    sticker_set.replace_sticker(&picture::encode_sticker(frame)?)
}

fn publish_picture(channel: &Channel, frame: &RgbImage) -> Result<()> {
    channel.post_picture(&picture::encode_png(frame)?)
}

fn render_current_debt() -> Result<RgbImage> {
    picture::render(treasury::fetch_current_debt()?)
}
