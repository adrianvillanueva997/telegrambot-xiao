use serde::Deserialize;

#[derive(Default, Debug, Clone, PartialEq, Deserialize)]
pub struct OpenWeather {
    pub coord: Coord,
    pub weather: Vec<Weather>,
    pub main: Main,
    pub visibility: Option<i32>,
    pub wind: Option<Wind>,
    pub clouds: Option<Clouds>,
    pub sys: Sys,
    pub timezone: i64,
    pub name: String,
}

#[derive(Default, Debug, Clone, PartialEq, Deserialize)]
pub struct Coord {
    pub lon: f64,
    pub lat: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Weather {
    pub main: String,
    pub description: String,
}

#[derive(Default, Debug, Clone, PartialEq, Deserialize)]
pub struct Main {
    pub temp: f64,
    pub feels_like: Option<f64>,
    pub temp_min: Option<f64>,
    pub temp_max: Option<f64>,
    pub pressure: Option<i64>,
    pub humidity: Option<i64>,
}

#[derive(Default, Debug, Clone, PartialEq, Deserialize)]
pub struct Wind {
    pub speed: Option<f64>,
    pub deg: Option<i64>,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Clouds {
    pub all: Option<i64>,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Sys {
    pub country: Option<String>,
    pub sunrise: Option<i64>,
    pub sunset: Option<i64>,
}
