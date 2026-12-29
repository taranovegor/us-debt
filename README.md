# US Debt

The program draws the current US debt on a TV news frame and publishes the picture as a Telegram sticker.
It takes the amount from the US Treasury.

## Commands

- `us-debt render <file.png>` saves the picture. `--amount` draws another number.
- `us-debt create-sticker-set` creates the sticker set. Run it once.
- `us-debt publish-sticker` replaces the sticker in the set.
- `us-debt schedule` replaces the sticker every day at 05:00 UTC. The container runs this command.
  After a failure it tries again every 10 minutes, up to 6 attempts in total.

## Settings

The Telegram commands read these variables from the environment or from `.env`:

| Variable | Value |
| --- | --- |
| `TELEGRAM_BOT_TOKEN` | Bot token |
| `TELEGRAM_USER_ID` | Telegram user who owns the set |
| `TELEGRAM_STICKER_SET` | Set name, must end with `_by_<bot username>` |

## Docker

1. Copy `.env.example` to `.env` and set the variables.
2. Run `make container-build` and `make container-up`.
3. Run `docker compose exec app us-debt create-sticker-set`.
