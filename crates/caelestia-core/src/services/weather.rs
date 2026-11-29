//! Bounded HTTPS weather client (`rustls`) and forecast parser.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::CoreError;

const MAX_WEATHER_BYTES: usize = 1_048_576;

/// Parsed weather snapshot for Dashboard & WeatherCards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeatherSnapshot {
    pub temp_c: f32,
    pub feels_like_c: f32,
    pub description: String,
    pub icon_name: String,
    pub wind_kmh: f32,
    pub hourly_temps_c: Vec<f32>,
}

/// Bounded HTTPS client for Open-Meteo weather JSON.
pub struct WeatherClient {
    http: reqwest::Client,
}

impl WeatherClient {
    /// Builds a `rustls`-backed HTTP client with a 10-second timeout.
    pub fn new() -> Result<Self, CoreError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| CoreError::Http(e.to_string()))?;
        Ok(Self { http })
    }

    /// Fetches Open-Meteo forecast for `(lat, lon)` with a 1 MiB response cap.
    pub async fn fetch_open_meteo(&self, lat: f64, lon: f64) -> Result<WeatherSnapshot, CoreError> {
        if !lat.is_finite()
            || !lon.is_finite()
            || !(-90.0..=90.0).contains(&lat)
            || !(-180.0..=180.0).contains(&lon)
        {
            return Err(CoreError::InvalidInput("invalid coordinates".into()));
        }
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={lat:.4}&longitude={lon:.4}&current=temperature_2m,apparent_temperature,weather_code,wind_speed_10m&hourly=temperature_2m&forecast_days=1"
        );
        let resp = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| CoreError::Http(e.to_string()))?;
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| CoreError::Http(e.to_string()))?;
        if bytes.len() > MAX_WEATHER_BYTES {
            return Err(CoreError::Security(
                "weather response exceeded 1 MiB cap".into(),
            ));
        }
        let raw = std::str::from_utf8(&bytes)
            .map_err(|_| CoreError::InvalidInput("non-UTF8 weather response".into()))?;
        Self::parse_open_meteo_json(raw)
    }

    /// Parses Open-Meteo JSON into a `WeatherSnapshot`.
    pub fn parse_open_meteo_json(raw: &str) -> Result<WeatherSnapshot, CoreError> {
        let v: serde_json::Value = serde_json::from_str(raw)?;
        let cur = v
            .get("current")
            .ok_or_else(|| CoreError::InvalidInput("missing current weather object".into()))?;
        let temp_c = cur
            .get("temperature_2m")
            .and_then(|x| x.as_f64())
            .unwrap_or(0.0) as f32;
        let feels_like_c = cur
            .get("apparent_temperature")
            .and_then(|x| x.as_f64())
            .unwrap_or(f64::from(temp_c)) as f32;
        let wind_kmh = cur
            .get("wind_speed_10m")
            .and_then(|x| x.as_f64())
            .unwrap_or(0.0) as f32;
        let code = cur
            .get("weather_code")
            .and_then(|x| x.as_u64())
            .unwrap_or(0);
        let (description, icon_name) = wmo_code_to_label(code);
        let hourly_temps_c = v
            .get("hourly")
            .and_then(|h| h.get("temperature_2m"))
            .and_then(|a| a.as_array())
            .map(|arr| {
                arr.iter()
                    .take(24)
                    .filter_map(|x| x.as_f64().map(|n| n as f32))
                    .collect()
            })
            .unwrap_or_default();

        Ok(WeatherSnapshot {
            temp_c,
            feels_like_c,
            description: description.to_string(),
            icon_name: icon_name.to_string(),
            wind_kmh,
            hourly_temps_c,
        })
    }
}

fn wmo_code_to_label(code: u64) -> (&'static str, &'static str) {
    match code {
        0 => ("Clear sky", "clear_day"),
        1..=3 => ("Partly cloudy", "partly_cloudy_day"),
        45 | 48 => ("Fog", "foggy"),
        51..=67 | 80..=82 => ("Rain", "rainy"),
        71..=77 | 85..=86 => ("Snow", "weather_snowy"),
        95..=99 => ("Thunderstorm", "thunderstorm"),
        _ => ("Cloudy", "cloud"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_open_meteo_payload() -> Result<(), Box<dyn std::error::Error>> {
        let json = r#"{"current":{"temperature_2m":22.5,"apparent_temperature":21.0,"weather_code":2,"wind_speed_10m":8.4},"hourly":{"temperature_2m":[19.0,20.5,22.5]}}"#;
        let snap = WeatherClient::parse_open_meteo_json(json)?;
        assert_eq!(snap.description, "Partly cloudy");
        assert_eq!(snap.hourly_temps_c.len(), 3);
        Ok(())
    }
}
