# US Debt

The program draws the current US debt on a TV news frame and publishes the picture to Telegram.
The picture appears as a sticker and as a channel post.
It takes the amount from the US Treasury.

## Commands

- `us-debt render <file.png>` saves the picture. `--amount` draws another number.
- `us-debt create-sticker-set` creates the sticker set. Run it once.
- `us-debt publish-sticker` replaces the sticker in the set.
- `us-debt publish-picture` posts the picture to the channel.
- `us-debt schedule` replaces the sticker and posts the picture every day at 10:00 Europe/Berlin.
  The container runs this command. If `TELEGRAM_CHANNEL` is empty, it only replaces the sticker.
  It skips the days when the debt has not changed, such as weekends and US holidays.
  It keeps the last published amount in `/var/lib/us-debt/last-amount`. `--state-file` sets another path.
  After a failure it tries again every 10 minutes, up to 6 attempts in total.

## Settings

The Telegram commands read these variables from the environment or from `.env`:

| Variable | Value |
| --- | --- |
| `TELEGRAM_BOT_TOKEN` | Bot token |
| `TELEGRAM_USER_ID` | Telegram user who owns the set |
| `TELEGRAM_STICKER_SET` | Set name, must end with `_by_<bot username>` |
| `TELEGRAM_CHANNEL` | Channel `@name` or numeric id |

Add the bot to the channel as an administrator who can post messages.

## Docker

1. Copy `.env.example` to `.env` and set the variables.
2. Run `make container-build` and `make container-up`.
3. Run `docker compose exec app us-debt create-sticker-set`.
