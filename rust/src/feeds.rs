//! Shared widget feed payloads (port of `src/types/widgetData.ts`).
//!
//! The JSON wire format is identical to the TypeScript and Swift twins:
//! an object with a `kind` discriminator plus the kind-specific fields.

use serde::{Deserialize, Serialize};

/// Weather payload. Optional fields are omitted from output when absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeatherPayload {
    pub location: String,
    pub temp_f: f64,
    pub condition: String,
    pub high_f: f64,
    pub low_f: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub humidity_pct: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind_mph: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StockQuote {
    pub symbol: String,
    pub price: f64,
    pub change_pct: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StocksPayload {
    pub as_of: String,
    pub quotes: Vec<StockQuote>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sparkline: Option<Vec<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicPayload {
    pub title: String,
    pub artist: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    pub duration_sec: f64,
    pub position_sec: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artwork_url: Option<String>,
}

/// Tagged union matching the TS `WidgetPayload` discriminated on `kind`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum WidgetPayload {
    Weather(WeatherPayload),
    Stocks(StocksPayload),
    Music(MusicPayload),
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEATHER_FIXTURE: &str = include_str!("../../public/fixtures/weather.json");
    const STOCKS_FIXTURE: &str = include_str!("../../public/fixtures/stocks.json");
    const MUSIC_FIXTURE: &str = include_str!("../../public/fixtures/music.json");

    #[test]
    fn parses_weather_fixture() {
        let p: WidgetPayload = serde_json::from_str(WEATHER_FIXTURE).unwrap();
        match p {
            WidgetPayload::Weather(w) => {
                assert_eq!(w.location, "San Fran");
                assert_eq!(w.temp_f, 72.0);
                assert_eq!(w.humidity_pct, Some(55.0));
                assert_eq!(w.wind_mph, Some(8.0));
            }
            other => panic!("expected weather, got {other:?}"),
        }
    }

    #[test]
    fn parses_stocks_fixture() {
        let p: WidgetPayload = serde_json::from_str(STOCKS_FIXTURE).unwrap();
        match p {
            WidgetPayload::Stocks(s) => {
                assert_eq!(s.as_of, "2026-10-07T18:00:00-04:00");
                assert_eq!(s.quotes.len(), 3);
                assert_eq!(s.quotes[1].symbol, "MSFT");
                assert_eq!(s.quotes[1].change_pct, -0.3);
                assert_eq!(s.sparkline.as_ref().map(Vec::len), Some(7));
            }
            other => panic!("expected stocks, got {other:?}"),
        }
    }

    #[test]
    fn parses_music_fixture_with_null_artwork() {
        let p: WidgetPayload = serde_json::from_str(MUSIC_FIXTURE).unwrap();
        match p {
            WidgetPayload::Music(m) => {
                assert_eq!(m.title, "Midnight City");
                assert_eq!(m.artwork_url, None);
                assert_eq!(m.position_sec, 36.0);
            }
            other => panic!("expected music, got {other:?}"),
        }
    }

    #[test]
    fn weather_round_trip_emits_kind_and_omits_absent_optionals() {
        let p = WidgetPayload::Weather(WeatherPayload {
            location: "San Fran".into(),
            temp_f: 72.0,
            condition: "Partly Cloudy".into(),
            high_f: 78.0,
            low_f: 62.0,
            humidity_pct: None,
            wind_mph: None,
        });
        let json = serde_json::to_string(&p).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["kind"], "weather");
        assert!(v.get("humidity_pct").is_none());
        assert!(v.get("wind_mph").is_none());
        let back: WidgetPayload = serde_json::from_str(&json).unwrap();
        assert_eq!(back, p);
    }

    #[test]
    fn fixtures_round_trip_losslessly() {
        for raw in [WEATHER_FIXTURE, STOCKS_FIXTURE, MUSIC_FIXTURE] {
            let p: WidgetPayload = serde_json::from_str(raw).unwrap();
            let again: WidgetPayload =
                serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
            assert_eq!(p, again);
        }
    }

    #[test]
    fn rejects_unknown_kind() {
        let raw = r#"{"kind":"traffic","location":"x"}"#;
        assert!(serde_json::from_str::<WidgetPayload>(raw).is_err());
    }

    #[test]
    fn rejects_missing_required_field() {
        // `high_f` is required by the contract.
        let raw = r#"{"kind":"weather","location":"x","temp_f":1,"condition":"c","low_f":0}"#;
        assert!(serde_json::from_str::<WidgetPayload>(raw).is_err());
    }
}
