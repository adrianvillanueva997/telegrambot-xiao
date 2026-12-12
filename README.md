# telegrambot-xiao

A single Telegram bot combining Ukranian's slash commands and Deficiente's message and media reactions. Commands remain slash commands; their text is also checked by the message handler. Ordinary text is not interpreted as a command.

## Running

Install Rust and FFmpeg, and configure the new bot in Telegram. Set:

- `TELOXIDE_TOKEN`: the new bot's token.
- `URL`: its publicly reachable HTTPS webhook URL (forwarded to port 8080).
- `openweather_key`: OpenWeather API key for `/weather`.
- `RUST_LOG` (optional): tracing filter, default `info`.
- `REMINDERS_CHAT_ID` (optional): numeric Telegram group ID. Leave unset to disable reminders.
- `VOSK_MODEL_PATH` (optional): path to the Spanish Vosk model. Leave unset to disable voice transcription.

```sh
cargo run --release
```

The bot must be able to receive ordinary group messages and documents for Deficiente's features; configure Telegram's bot privacy settings and group permissions accordingly. Do not run another webhook or polling consumer using the same token.

The `/weather` command resolves a city with OpenWeather's Geocoding API and uses the first match; include a country code (for example, `/weather London,GB`) to disambiguate. It then requests current weather separately, so each lookup makes two API calls.

Media downloads are limited to 20 MB and must use a public HTTP(S) address. Redirect destinations are checked against the same restriction, with at most five redirects. FFmpeg conversions have a timeout and output size limit.

## Reminders

When `REMINDERS_CHAT_ID` is set, the bot sends special-date messages at midnight, the Thursday greeting at midnight on Thursdays, and tomorrow's Spanish public holidays at 21:00, all in `Europe/Madrid`. It queries OpenHolidaysAPI; holiday reminders use Telegram HTML formatting, while special-date messages remain plain text. Stop the old reminders bot before enabling this scheduler to avoid duplicate messages. Jobs are in memory: reminders missed during downtime are not replayed, and running multiple replicas can send duplicates. `/status` reports feature configuration, not service health. Scheduler startup, sends, and holiday lookup failures are logged; transient holiday lookup failures are retried up to three times. Failed Telegram sends are not retried because delivery can be ambiguous.

## Voice transcription

Set `VOSK_MODEL_PATH=/opt/vosk-model` to enable transcription in the production image. The image build asks Vosk for its default small Spanish model without pinning a version. CI caches the model for the current UTC calendar week; the first image build in a new week refreshes it and requires access to Vosk's model servers. Builds within the same week may reuse the cached model. The bot starts one Python worker when a voice message arrives; it loads the model and processes one recording at a time. The worker exits when the queue empties to release its memory, so the next job reloads the model. At most four jobs can be active or queued. Voice messages are limited to 10 minutes and 20 MB. The bot shows a typing indicator and updates a reply as recognition progresses. A transcription is allowed up to 15 minutes of processing; a timed-out or failed worker is restarted for subsequent jobs. Stop the old transcriber before enabling this feature in the same group to avoid duplicate replies.

For local development, install FFmpeg and Python 3.15, run `just sync`, and set `TRANSCRIBER_PYTHON` to the absolute path of `.venv/bin/python` and `VOSK_MODEL_PATH` to an extracted Spanish Vosk model directory. Run the bot from the repository root. `TRANSCRIBER_WORKER` optionally overrides the worker script path. macOS uses Vosk 0.3.44 because 0.3.45 does not provide a macOS wheel.

## Development

Install the pinned tools with `mise install`, then run `prek install` to enable the checks before commits. Run `prek run --all-files` manually at any time. Use `just` to list common project commands.

## Production deployment

`compose.yaml` targets the existing Traefik setup, not local development. It uses the published GHCR image and the external `proxy` network. Set `TELOXIDE_TOKEN`, `URL`, `OPENWEATHER_KEY`, and `BOT_HOST` (the hostname of `URL`), plus `REMINDERS_CHAT_ID` if reminders are wanted, then run `docker compose up -d`. The proxy must provide the `http` and `https` entrypoints and the `letsencrypt` certificate resolver. Pushes to `main` that change application code, image inputs, dependencies, or the publish workflow publish the amd64 image tagged `latest`; release tags such as `v1.0.0` publish versioned images regardless of changed files. CI builds and smoke-tests the image when relevant files change; newer commits cancel older CI runs for the same pull request. Publishing runs independently of CI.

## Checks

```sh
just check         # Rust and Python checks
just rust-check    # Rust formatting, lint and tests
just python-check  # Ruff, Pyrefly, Bandit and Python tests
```

For Ruff and Bandit alone, `uv sync --locked --only-group dev` installs the shared tools without the runtime dependency.
