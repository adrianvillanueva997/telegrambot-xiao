use std::{env, sync::OnceLock, time::Duration};

use super::model::OpenWeather;

#[derive(Debug, PartialEq, Eq)]
pub enum WeatherError {
    NotFound,
    Unavailable,
}

/// Retrieves the weather information for a given city.
///
/// # Errors
///
/// Returns `NotFound` if the city does not exist, or `Unavailable` if the
/// service is misconfigured, unreachable, or returns invalid data.
pub async fn get_weather(city: &str) -> Result<OpenWeather, WeatherError> {
    static CLIENT: OnceLock<Result<reqwest::Client, reqwest::Error>> = OnceLock::new();
    let key = env::var("openweather_key").map_err(|_| WeatherError::Unavailable)?;
    fetch_weather(
        CLIENT
            .get_or_init(|| {
                reqwest::Client::builder()
                    .timeout(Duration::from_secs(10))
                    .build()
            })
            .as_ref()
            .map_err(|_| WeatherError::Unavailable)?,
        "https://api.openweathermap.org/",
        city,
        &key,
    )
    .await
}

async fn fetch_weather(
    client: &reqwest::Client,
    base_url: &str,
    city: &str,
    key: &str,
) -> Result<OpenWeather, WeatherError> {
    #[derive(serde::Deserialize)]
    struct Location {
        lat: f64,
        lon: f64,
    }

    let base = url::Url::parse(base_url).map_err(|_| WeatherError::Unavailable)?;
    let mut geocoding = base
        .join("/geo/1.0/direct")
        .map_err(|_| WeatherError::Unavailable)?;
    geocoding
        .query_pairs_mut()
        .append_pair("q", city)
        .append_pair("limit", "1")
        .append_pair("appid", key);
    let locations = client
        .get(geocoding)
        .send()
        .await
        .map_err(|_| WeatherError::Unavailable)?
        .error_for_status()
        .map_err(|_| WeatherError::Unavailable)?
        .json::<Vec<Location>>()
        .await
        .map_err(|_| WeatherError::Unavailable)?;
    let location = locations.first().ok_or(WeatherError::NotFound)?;
    let mut url = base
        .join("/data/2.5/weather")
        .map_err(|_| WeatherError::Unavailable)?;
    url.query_pairs_mut()
        .append_pair("lat", &location.lat.to_string())
        .append_pair("lon", &location.lon.to_string())
        .append_pair("appid", key)
        .append_pair("units", "metric");
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|_| WeatherError::Unavailable)?;
    let weather = response
        .error_for_status()
        .map_err(|_| WeatherError::Unavailable)?
        .json::<OpenWeather>()
        .await
        .map_err(|_| WeatherError::Unavailable)?;
    if weather.name.is_empty() || weather.weather.is_empty() {
        return Err(WeatherError::Unavailable);
    }
    Ok(weather)
}

#[cfg(test)]
mod tests {
    use super::{WeatherError, fetch_weather};
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    const VALID: &str = r#"{"coord":{"lon":1.0,"lat":2.0},"weather":[{"id":1,"main":"Clear","description":"clear","icon":"01d"}],"base":"stations","main":{"temp":1.0,"feels_like":2.0,"temp_min":0.0,"temp_max":3.0,"pressure":1000,"humidity":50},"visibility":10000,"wind":{"speed":1.0,"deg":90},"clouds":{"all":0},"dt":1,"sys":{"type":1,"id":1,"country":"ES","sunrise":1,"sunset":2},"timezone":0,"id":1,"name":"Madrid","cod":200}"#;

    async fn request(
        responses: Vec<(&str, &str)>,
    ) -> (Result<super::OpenWeather, WeatherError>, Vec<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let responses: Vec<_> = responses
            .into_iter()
            .map(|(status, body)| {
                format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
            })
            .collect();
        let server = thread::spawn(move || {
            responses
                .into_iter()
                .map(|response| {
                    let (mut stream, _) = listener.accept().unwrap();
                    let mut buffer = [0; 4096];
                    let n = stream.read(&mut buffer).unwrap();
                    stream.write_all(response.as_bytes()).unwrap();
                    String::from_utf8(buffer[..n].to_vec()).unwrap()
                })
                .collect()
        });
        let result = fetch_weather(
            &reqwest::Client::new(),
            &format!("http://{address}"),
            "A&B #ñ",
            "key&value",
        )
        .await;
        (result, server.join().unwrap())
    }

    #[tokio::test]
    async fn geocodes_and_fetches_weather_by_coordinates() {
        let (result, requests) = request(vec![
            ("200 OK", r#"[{"lat":2.0,"lon":1.0}]"#),
            ("200 OK", VALID),
        ])
        .await;
        assert_eq!(result.unwrap().name, "Madrid");
        assert!(
            requests[0]
                .starts_with("GET /geo/1.0/direct?q=A%26B+%23%C3%B1&limit=1&appid=key%26value ")
        );
        assert!(
            requests[1]
                .starts_with("GET /data/2.5/weather?lat=2&lon=1&appid=key%26value&units=metric ")
        );
    }

    #[tokio::test]
    async fn handles_empty_results_and_failures() {
        for (status, body, expected) in [
            ("200 OK", "[]", WeatherError::NotFound),
            ("401 Unauthorized", "{}", WeatherError::Unavailable),
            ("200 OK", "invalid", WeatherError::Unavailable),
        ] {
            assert_eq!(request(vec![(status, body)]).await.0.unwrap_err(), expected);
        }
        for (status, body) in [
            ("500 Internal Server Error", "{}"),
            ("200 OK", "invalid"),
            ("200 OK", "{}"),
        ] {
            assert_eq!(
                request(vec![
                    ("200 OK", r#"[{"lat":2.0,"lon":1.0}]"#),
                    (status, body)
                ])
                .await
                .0
                .unwrap_err(),
                WeatherError::Unavailable
            );
        }
    }

    #[tokio::test]
    async fn handles_connection_failure() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        assert_eq!(
            fetch_weather(
                &reqwest::Client::new(),
                &format!("http://{address}"),
                "Madrid",
                "key"
            )
            .await
            .unwrap_err(),
            WeatherError::Unavailable
        );
    }
}
