#![warn(clippy::pedantic)]
#![allow(unreachable_code)] // Teloxide's command derive triggers this on newer Rust.

pub mod utils;
pub mod weather;

use chrono::DateTime;
use teloxide::{
    prelude::*,
    types::{ParseMode, ReplyParameters},
    utils::command::BotCommands,
};
use utils::usernames::Username;
use weather::openweather::{WeatherError, get_weather};

fn format_time(timestamp: i64, offset: i64) -> String {
    i32::try_from(offset)
        .ok()
        .and_then(chrono::FixedOffset::east_opt)
        .zip(DateTime::from_timestamp(timestamp, 0))
        .map_or_else(
            || "N/A".to_string(),
            |(offset, dt)| dt.with_timezone(&offset).format("%H:%M").to_string(),
        )
}

fn get_wind_direction(deg: i64) -> &'static str {
    match deg.rem_euclid(360) {
        0..=22 | 338..=359 => "N ⬇️",
        23..=67 => "NE ↙️",
        68..=112 => "E ⬅️",
        113..=157 => "SE ↖️",
        158..=202 => "S ⬆️",
        203..=247 => "SW ↗️",
        248..=292 => "W ➡️",
        _ => "NW ↘️",
    }
}

fn format_weather(weather: &weather::model::OpenWeather) -> String {
    let condition = weather.weather.first();
    let value = |value: Option<i64>, unit: &str| {
        value.map_or_else(|| "N/A".to_string(), |v| format!("{v}{unit}"))
    };
    let temperature =
        |value: Option<f64>| value.map_or_else(|| "N/A".to_string(), |v| format!("{v:.1} °C"));
    let wind_speed = weather
        .wind
        .as_ref()
        .and_then(|wind| wind.speed)
        .map_or_else(
            || "N/A".to_string(),
            |speed| format!("{:.1} km/h", speed * 3.6),
        );
    let wind_direction = weather.wind.as_ref().and_then(|wind| wind.deg).map_or_else(
        || "N/A".to_string(),
        |deg| format!("{} ({deg}°)", get_wind_direction(deg)),
    );
    let sun_time = |timestamp: Option<i64>| {
        timestamp.map_or_else(
            || "N/A".to_string(),
            |time| format_time(time, weather.timezone),
        )
    };
    format!(
        "🌍 <b>{}, {}</b>\n📍 {:.2}°, {:.2}°\n\n🌦️ <b>{} · {}</b>\n🌡️ <b>{:.1} °C</b> · feels like {}\n   Current area range: {}–{}\n\n💨 Wind: {} · {}\n💧 Humidity: {} · ☁️ Clouds: {}\n🧭 Pressure: {} · 👁️ Visibility: {}\n\n🌅 Sunrise: {} · Sunset: {} (local time)",
        teloxide::utils::html::escape(&weather.name),
        teloxide::utils::html::escape(weather.sys.country.as_deref().unwrap_or("N/A")),
        weather.coord.lat,
        weather.coord.lon,
        teloxide::utils::html::escape(condition.map_or("N/A", |c| &c.main)),
        teloxide::utils::html::escape(condition.map_or("N/A", |c| &c.description)),
        weather.main.temp,
        temperature(weather.main.feels_like),
        temperature(weather.main.temp_min),
        temperature(weather.main.temp_max),
        wind_speed,
        wind_direction,
        value(weather.main.humidity, "%"),
        value(weather.clouds.as_ref().and_then(|clouds| clouds.all), "%"),
        value(weather.main.pressure, " hPa"),
        weather.visibility.map_or_else(
            || "N/A".to_string(),
            |v| format!("{:.1} km ({v} m)", f64::from(v) / 1000.0)
        ),
        sun_time(weather.sys.sunrise),
        sun_time(weather.sys.sunset),
    )
}

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "Available commands:")]
pub enum Command {
    #[command(description = "display this text.")]
    Help,
    #[command(description = "show configured bot features.")]
    Status,
    #[command(description = "invite players to Dota.")]
    Dota,
    #[command(description = "invite players to Civilization V.")]
    Civ,
    #[command(description = "invite players to CS2.")]
    Cs,
    #[command(description = "invite players to Hunt.")]
    Hunt,
    #[command(description = "invite players to Pokémon GO.")]
    Pokemongo,
    #[command(description = "invite players to Gartic or Pinturillo.")]
    Telefonillo,
    #[command(description = "show current weather for a location.")]
    Weather { location: String },
    #[command(description = "invite players to Deadlock.")]
    Deadlock,
    #[command(description = "invite players to Overwatch.")]
    Overwatch,
    #[command(description = "invite players to Rust.")]
    Rust,
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::{Command, format_time, format_weather, get_wind_direction};
    use crate::commands::weather::model::OpenWeather;
    use teloxide::utils::command::BotCommands;

    #[test]
    fn formats_weather_in_the_location_timezone_and_escapes_html() {
        let weather: OpenWeather = serde_json::from_str(r#"{
            "coord":{"lat":35.7,"lon":139.74},
            "name":"A & B", "timezone":3600,
            "weather":[{"main":"Clouds", "description":"<cloudy>"}],
            "main":{"temp":18.0,"feels_like":17.0,"temp_min":16.0,"temp_max":19.0,"humidity":55,"pressure":1010},
            "wind":{"speed":3.4,"deg":45}, "clouds":{"all":75}, "visibility":6000,
            "sys":{"country":"ES","sunrise":0,"sunset":3600}
        }"#).unwrap();
        assert_eq!(
            format_weather(&weather),
            "🌍 <b>A &amp; B, ES</b>\n📍 35.70°, 139.74°\n\n🌦️ <b>Clouds · &lt;cloudy&gt;</b>\n🌡️ <b>18.0 °C</b> · feels like 17.0 °C\n   Current area range: 16.0 °C–19.0 °C\n\n💨 Wind: 12.2 km/h · NE ↙️ (45°)\n💧 Humidity: 55% · ☁️ Clouds: 75%\n🧭 Pressure: 1010 hPa · 👁️ Visibility: 6.0 km (6000 m)\n\n🌅 Sunrise: 01:00 · Sunset: 02:00 (local time)"
        );
        assert_eq!(format_time(0, -18000), "19:00");
        assert_eq!(format_time(0, 86400), "N/A");
        assert_eq!(get_wind_direction(350), "N ⬇️");
    }

    #[test]
    fn formats_missing_optional_weather_data() {
        let weather: OpenWeather = serde_json::from_str(
            r#"{
            "coord":{"lat":0,"lon":0}, "name":"Test", "timezone":0,
            "weather":[{"main":"Clear","description":"clear sky"}],
            "main":{"temp":10}, "sys":{}
        }"#,
        )
        .unwrap();
        let output = format_weather(&weather);
        assert!(output.contains("Current area range: N/A–N/A"));
        assert!(output.contains("Wind: N/A · N/A"));
        assert!(output.contains("Humidity: N/A · ☁️ Clouds: N/A"));
        assert!(output.contains("Sunrise: N/A · Sunset: N/A"));
    }

    #[test]
    fn help_describes_the_correct_commands() {
        let descriptions = Command::descriptions().to_string();
        for expected in [
            "/hunt — invite players to Hunt.",
            "/pokemongo — invite players to Pokémon GO.",
            "/telefonillo — invite players to Gartic or Pinturillo.",
            "/weather — show current weather for a location.",
        ] {
            assert!(
                descriptions.contains(expected),
                "missing {expected}: {descriptions}"
            );
        }
    }

    #[test]
    fn parses_telegram_commands_only() {
        assert!(matches!(
            Command::parse("/dota", "xiao_bot"),
            Ok(Command::Dota)
        ));
        assert!(matches!(
            Command::parse("/dota@xiao_bot", "xiao_bot"),
            Ok(Command::Dota)
        ));
        assert!(matches!(
            Command::parse("/status", "xiao_bot"),
            Ok(Command::Status)
        ));
        assert!(Command::parse("dota", "xiao_bot").is_err());
        assert!(Command::parse("/dota@another_bot", "xiao_bot").is_err());
        assert!(
            matches!(Command::parse("/weather Madrid", "xiao_bot"), Ok(Command::Weather { location }) if location == "Madrid")
        );
    }
}

/// Executes the specified command.
///
/// # Arguments
///
/// * `bot` - The bot instance.
/// * `msg` - The message that triggered the command.
/// * `cmd` - The command to execute.
///
/// # Errors
///
/// Returns an error if there was a problem executing the command.
#[allow(clippy::too_many_lines)]
pub async fn commands(bot: Bot, msg: Message, cmd: Command) -> ResponseResult<()> {
    match cmd {
        Command::Help => {
            bot.send_message(msg.chat.id, Command::descriptions().to_string())
                .await?
        }
        Command::Status => {
            let enabled = |name| {
                if std::env::var(name).is_ok_and(|value| !value.is_empty()) {
                    "configured"
                } else {
                    "disabled"
                }
            };
            bot.send_message(
                msg.chat.id,
                format!(
                    "⚙️ <b>Bot configuration</b>\n\n📅 Reminders: {}\n🎙️ Transcription: {}\n🕒 Reminder time zone: Europe/Madrid\n\nConfiguration only; service health is not checked.",
                    enabled("REMINDERS_CHAT_ID"),
                    enabled("VOSK_MODEL_PATH")
                ),
            )
            .parse_mode(ParseMode::Html)
            .await?
        }
        Command::Overwatch => {
            bot.send_message(msg.chat.id, format!("🎮 <b>Overwatch</b>\n\n{} {} {} {} {}",
                Username::Javi.telegram_handle(),
                Username::DarkTrainer.telegram_handle(),
                Username::Red.telegram_handle(),
                Username::Andres.telegram_handle(),
                Username::Mario.telegram_handle()
                ),
            ).parse_mode(ParseMode::Html)
            .await?
        }

        Command::Rust => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "🪨 <b>RUST</b>\n\n<i>La isla de los calvarios desnudos os llama.</i>\n\n{} {} {} {} {}",
                    Username::DarkTrainer.telegram_handle(),
                    Username::Sauturn.telegram_handle(),
                    Username::Javi.telegram_handle(),
                    Username::Mario.telegram_handle(),
                    Username::Awe.telegram_handle(),
                ),
            )
            .parse_mode(ParseMode::Html)
            .await?
        }

        Command::Deadlock | Command::Dota => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "🎮 <b>Defensa del viejales</b>\n\n⚔️ <i>Dota/Deadlock</i>\n{} {} {} {} {} {}",
                    Username::TheXiao77.telegram_handle(),
                    Username::Javi.telegram_handle(),
                    Username::DarkTrainer.telegram_handle(),
                    Username::Dvdgg.telegram_handle(),
                    Username::Victor.telegram_handle(),
                    Username::Snak.telegram_handle(),
                ),
            )
            .parse_mode(ParseMode::Html)
            .await?
        }

        Command::Civ => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "🏛️ <b>BUILD AN EMPIRE!</b>\n\n🗺️ <i>Civilization V</i>\n{} {} {} {} {} {}",
                    Username::Javi.telegram_handle(),
                    Username::DarkTrainer.telegram_handle(),
                    Username::Sauturn.telegram_handle(),
                    Username::Awe.telegram_handle(),
                    Username::Jaime.telegram_handle(),
                    Username::Davas.telegram_handle(),
                ),
            )
            .parse_mode(ParseMode::Html)
            .await?
        }

        Command::Cs => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "🔫 <b>Rush B!</b>\n\n🎯 <i>CS2</i>\n{} {} {} {} {} {} {} {} {} {}",
                    Username::TheXiao77.telegram_handle(),
                    Username::DarkTrainer.telegram_handle(),
                    Username::Sauturn.telegram_handle(),
                    Username::Awe.telegram_handle(),
                    Username::Jaime.telegram_handle(),
                    Username::Davas.telegram_handle(),
                    Username::Javi.telegram_handle(),
                    Username::Red.telegram_handle(),
                    Username::DrDvd.telegram_handle(),
                    Username::Toxic.telegram_handle(),
                ),
            )
            .parse_mode(ParseMode::Html)
            .await?
        }
        Command::Hunt => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "🔍 <b>TIME TO HUNT!</b>\n\n👹 <i>Hunt</i>\n{} {} {} {} {}",
                    Username::DarkTrainer.telegram_handle(),
                    Username::Sauturn.telegram_handle(),
                    Username::Davas.telegram_handle(),
                    Username::Mario.telegram_handle(),
                    Username::Toxic.telegram_handle(),
                ),
            )
            .parse_mode(ParseMode::Html)
            .await?
        }
        Command::Pokemongo => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "🔴 <b>GOTTA CATCH 'EM ALL!</b>\n\n⚡ <i>Pokémon GO Squad</i>\n{} {} {} {} {}",
                    Username::Javi.telegram_handle(),
                    Username::DarkTrainer.telegram_handle(),
                    Username::Sauturn.telegram_handle(),
                    Username::Garfu.telegram_handle(),
                    Username::Mario.telegram_handle(),
                ),
            )
            .parse_mode(ParseMode::Html)
            .await?
        }

        Command::Telefonillo => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "🎨 <b>A dibujar mortadelos!</b>\n\n🖌️ <i>Gartic/Pinturillo</i>\n{} {} {} {} {} {} {} {} {} {}",
                    Username::TheXiao77.telegram_handle(),
                    Username::Javi.telegram_handle(),
                    Username::Awe.telegram_handle(),
                    Username::Sauturn.telegram_handle(),
                    Username::Davas.telegram_handle(),
                    Username::Dvdgg.telegram_handle(),
                    Username::Victor.telegram_handle(),
                    Username::DrDvd.telegram_handle(),
                    Username::Jaime.telegram_handle(),
                    Username::DarkTrainer.telegram_handle(),
                ),
            )
            .parse_mode(ParseMode::Html)
            .await?
        }

        Command::Weather { location } => {
            if location.trim().is_empty() {
                bot.send_message(
                    msg.chat.id,
                    "🌍 <b>Weather Check!</b>\n\nUsage: <code>/weather [location]</code>\n\nExample: <code>/weather Toledo</code>",
                )
                .parse_mode(ParseMode::Html)
                .await?
            } else {
                match get_weather(&location).await {
                    Err(error) => {
                        let message = match error {
                            WeatherError::NotFound => "❌ Location not found. Check the spelling and try again.",
                            WeatherError::Unavailable => "⚠️ Weather service unavailable. Please try again later.",
                        };
                        bot.send_message(msg.chat.id, message)
                            .reply_parameters(ReplyParameters::new(msg.id))
                            .await?
                    }
                    Ok(weather) => {
                        let message = format_weather(&weather);
                    bot.send_message(msg.chat.id, message)
                        .parse_mode(ParseMode::Html)
                        .reply_parameters(ReplyParameters::new(msg.id))
                        .await?
                    }
                }
            }
        }
    };
    Ok(())
}
