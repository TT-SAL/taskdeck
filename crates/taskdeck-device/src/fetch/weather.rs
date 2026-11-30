//! The weather (device.md §13.2, DEV-WX-001 to DEV-WX-003): today's
//! Open-Meteo request for one place with exactly two decimals, through the
//! address guard, no redirect, 10,000 ms, at most 1,048,576 bytes; the
//! report of `weather::build_report`; and `weather.tdk`'s layout (§6.4.12).

use std::sync::Arc;
use std::time::Instant;

use serde::Deserialize;
use taskdeck_core::weather::{Day, Hour, Now, Report, WeatherResponse, build_report, sky_symbol};

use super::{Code, Config, Get, WEATHER_TIMEOUT, get};
use crate::store::codec::{Cur, fmt};
use crate::{DeviceError, WeatherSource};

/// The `User-Agent` of every Open-Meteo request (device.md §10.2).
pub(crate) const USER_AGENT: &str = "TaskDeck-Weather/1";
/// Open-Meteo's host (§13.2).
pub(crate) const HOST: &str = "api.open-meteo.com";
/// The largest answer read (§13.2).
pub(crate) const BODY_MAX: u64 = 1_048_576;
/// Today's `FORECAST_DAYS` (weather.rs).
const FORECAST_DAYS: u32 = 7;

/// Hundredths of a degree with exactly two decimals, in decimal
/// (DEV-WX-001): `5237` is `52.37`, `-12` is `-0.12`.
pub(crate) fn two_decimals(v: i32) -> String {
    let sign = if v < 0 { "-" } else { "" };
    let a = v.unsigned_abs();
    format!("{sign}{}.{:02}", a / 100, a % 100)
}

/// Today's path and query (weather.rs:291-299) for a place (DEV-WX-001:
/// the coordinates and nothing else of the device or the board).
pub(crate) fn path(lat: i32, lon: i32) -> String {
    format!(
        "/v1/forecast?latitude={}&longitude={}\
        &current=temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m,wind_gusts_10m,wind_direction_10m,relative_humidity_2m,precipitation\
        &hourly=temperature_2m,apparent_temperature,weather_code,is_day,precipitation_probability,precipitation,wind_speed_10m,wind_gusts_10m,wind_direction_10m,uv_index,relative_humidity_2m\
        &daily=weather_code,temperature_2m_max,temperature_2m_min,apparent_temperature_max,apparent_temperature_min,precipitation_sum,precipitation_probability_max,wind_speed_10m_max,wind_gusts_10m_max,uv_index_max,sunrise,sunset\
        &wind_speed_unit=ms&timezone=auto&forecast_days={FORECAST_DAYS}",
        two_decimals(lat),
        two_decimals(lon),
    )
}

/// One attempt (§13.2 "The request"): `Ok` with the report (its
/// `fetched_at` still 0), or why not.
pub(crate) fn once(cfg: &Config, lat: i32, lon: i32) -> Result<Report, Code> {
    let deadline = Instant::now() + WEATHER_TIMEOUT;
    #[allow(unused_mut)]
    let (mut scheme, mut host, mut port) = ("https", HOST.to_string(), 443u16);
    #[cfg(feature = "test-trust")]
    if let Some(o) = &cfg.weather_origin {
        let (h, p) = o.rsplit_once(':').ok_or(Code::Connect)?;
        (scheme, host, port) = ("http", h.to_string(), p.parse().map_err(|_| Code::Connect)?);
    }
    let addr = cfg.resolver.pin(&host, port, deadline)?;
    let url = format!("{scheme}://{host}:{port}{}", path(lat, lon));
    let g = Get { url: &url, addr, user_agent: USER_AGENT, accept: None, headers: Vec::new(), limit: BODY_MAX, deadline };
    let a = get(cfg.tls.as_ref(), &g)?;
    // No redirect is followed: a `3xx` is a failure like any other status.
    if a.status != 200 {
        return Err(Code::Status(a.status));
    }
    let json: WeatherResponse = serde_json::from_slice(&a.body).map_err(|_| Code::Parse)?;
    Ok(build_report(&json, [lat as f32 / 100.0, lon as f32 / 100.0]))
}

/// A report as kept (`weather.tdk`, §6.4.12; memory in local-only mode).
#[derive(Clone, Debug)]
pub(crate) struct Stored {
    pub(crate) fetched_ms: i64,
    pub(crate) source: WeatherSource,
    pub(crate) lat: i32,
    pub(crate) lon: i32,
    pub(crate) report: Arc<Report>,
}

impl Stored {
    /// `fetched_ms i64 ‖ source u8 (1 home, 2 own place) ‖ lat i32 ‖ lon
    /// i32 ‖ vb32(report)` (§6.4.12).
    pub(crate) fn encode(&self) -> Result<Vec<u8>, DeviceError> {
        let json = serde_json::to_vec(&*self.report).map_err(|_| fmt())?;
        if json.len() as u64 > BODY_MAX {
            return Err(fmt());
        }
        let mut o = Vec::with_capacity(21 + json.len());
        o.extend_from_slice(&self.fetched_ms.to_be_bytes());
        o.push(match self.source {
            WeatherSource::Home => 1,
            WeatherSource::Own => 2,
        });
        o.extend_from_slice(&self.lat.to_be_bytes());
        o.extend_from_slice(&self.lon.to_be_bytes());
        o.extend_from_slice(&(json.len() as u32).to_be_bytes());
        o.extend_from_slice(&json);
        Ok(o)
    }

    pub(crate) fn decode(b: &[u8]) -> Result<Stored, DeviceError> {
        let mut c = Cur(b);
        let fetched_ms = c.i64()?;
        let source = match c.u8()? {
            1 => WeatherSource::Home,
            2 => WeatherSource::Own,
            _ => return Err(fmt()),
        };
        let lat = c.u32()? as i32;
        let lon = c.u32()? as i32;
        let json = c.vb32(BODY_MAX as usize)?;
        c.end()?;
        if !(-9_000..=9_000).contains(&lat) || !(-18_000..=18_000).contains(&lon) {
            return Err(fmt());
        }
        let r: ReportIn = serde_json::from_slice(json).map_err(|_| fmt())?;
        Ok(Stored { fetched_ms, source, lat, lon, report: Arc::new(r.into_report()) })
    }
}

/// A number the report wrote; `null` (a NaN written by `serde_json`) reads
/// back as NaN.
#[derive(Deserialize)]
#[serde(transparent)]
struct F(Option<f64>);

impl F {
    fn v(&self) -> f64 {
        self.0.unwrap_or(f64::NAN)
    }
}

/// `Report` read back: the core's type serialises only, and its symbol
/// names are `&'static str`, which `sky_symbol` gives again from the code.
#[derive(Deserialize)]
struct ReportIn {
    place: String,
    latitude: F,
    longitude: F,
    timezone: String,
    utc_offset_seconds: i64,
    fetched_at: u64,
    now: Option<NowIn>,
    hours: Vec<HourIn>,
    days: Vec<DayIn>,
}

#[derive(Deserialize)]
struct NowIn {
    temp: F,
    feels: F,
    code: i32,
    day: bool,
    wind: F,
    gust: F,
    dir: i32,
    humidity: i32,
    mm: F,
}

#[derive(Deserialize)]
struct HourIn {
    t: String,
    temp: F,
    feels: F,
    code: i32,
    day: bool,
    pop: i32,
    mm: F,
    wind: F,
    gust: F,
    dir: i32,
    uv: F,
    humidity: i32,
}

#[derive(Deserialize)]
struct DayIn {
    date: String,
    code: i32,
    high: F,
    low: F,
    feels_high: F,
    feels_low: F,
    mm: F,
    pop: i32,
    wind: F,
    gust: F,
    uv: F,
    sunrise: String,
    sunset: String,
}

impl ReportIn {
    fn into_report(self) -> Report {
        Report {
            place: self.place,
            latitude: self.latitude.v() as f32,
            longitude: self.longitude.v() as f32,
            timezone: self.timezone,
            utc_offset_seconds: self.utc_offset_seconds,
            fetched_at: self.fetched_at,
            now: self.now.map(|n| Now {
                temp: n.temp.v(),
                feels: n.feels.v(),
                code: n.code,
                sym: sky_symbol(n.code, n.day),
                day: n.day,
                wind: n.wind.v(),
                gust: n.gust.v(),
                dir: n.dir,
                humidity: n.humidity,
                mm: n.mm.v(),
            }),
            hours: self
                .hours
                .into_iter()
                .map(|h| Hour {
                    t: h.t,
                    temp: h.temp.v(),
                    feels: h.feels.v(),
                    code: h.code,
                    sym: sky_symbol(h.code, h.day),
                    day: h.day,
                    pop: h.pop,
                    mm: h.mm.v(),
                    wind: h.wind.v(),
                    gust: h.gust.v(),
                    dir: h.dir,
                    uv: h.uv.v(),
                    humidity: h.humidity,
                })
                .collect(),
            days: self
                .days
                .into_iter()
                .map(|d| Day {
                    date: d.date,
                    code: d.code,
                    sym: sky_symbol(d.code, true),
                    high: d.high.v(),
                    low: d.low.v(),
                    feels_high: d.feels_high.v(),
                    feels_low: d.feels_low.v(),
                    mm: d.mm.v(),
                    pop: d.pop,
                    wind: d.wind.v(),
                    gust: d.gust.v(),
                    uv: d.uv.v(),
                    sunrise: d.sunrise,
                    sunset: d.sunset,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A small Open-Meteo answer (two hours, one day).
    pub(crate) const ANSWER: &str = r#"{"timezone":"Europe/Helsinki","utc_offset_seconds":7200,
        "current":{"temperature_2m":-3.5,"apparent_temperature":-8.0,"weather_code":71,"is_day":1,"wind_speed_10m":4.0,"wind_gusts_10m":9.0,"wind_direction_10m":200,"relative_humidity_2m":90,"precipitation":0.2},
        "hourly":{"time":["2026-11-29T10:00","2026-11-29T11:00"],"temperature_2m":[-3.5,-3.0],"apparent_temperature":[-8.0,null],"weather_code":[71,3],"is_day":[1,1],"precipitation_probability":[80,20],"precipitation":[0.2,0.0],"wind_speed_10m":[4.0,3.0],"wind_gusts_10m":[9.0,7.0],"wind_direction_10m":[200,210],"uv_index":[0.1,0.2],"relative_humidity_2m":[90,85]},
        "daily":{"time":["2026-11-29"],"weather_code":[71],"temperature_2m_max":[-1.0],"temperature_2m_min":[-6.0],"apparent_temperature_max":[-4.0],"apparent_temperature_min":[-11.0],"precipitation_sum":[2.0],"precipitation_probability_max":[80],"wind_speed_10m_max":[5.0],"wind_gusts_10m_max":[11.0],"uv_index_max":[0.4],"sunrise":["2026-11-29T09:01"],"sunset":["2026-11-29T15:20"]}}"#;

    /// DEV-WX-001: exactly two decimals, in decimal.
    #[test]
    fn two_decimals_dev_wx_001() {
        assert_eq!(two_decimals(5237), "52.37");
        assert_eq!(two_decimals(-12), "-0.12");
        assert_eq!(two_decimals(0), "0.00");
        assert_eq!(two_decimals(-18_000), "-180.00");
        assert_eq!(two_decimals(5), "0.05");
        let p = path(6017, 2494);
        assert!(p.starts_with("/v1/forecast?latitude=60.17&longitude=24.94&current="), "{p}");
        assert!(p.ends_with("&forecast_days=7"));
    }

    /// §6.4.12: `weather.tdk`'s plaintext round-trips, the report with it.
    #[test]
    fn stored_round_trip() {
        let json: WeatherResponse = serde_json::from_str(ANSWER).unwrap();
        let mut r = build_report(&json, [60.17, 24.94]);
        r.fetched_at = 1_764_410_000;
        let s = Stored { fetched_ms: 1_764_410_000_123, source: WeatherSource::Own, lat: 6017, lon: 2494, report: Arc::new(r) };
        let b = s.encode().unwrap();
        assert_eq!(b[8], 2);
        let back = Stored::decode(&b).unwrap();
        assert_eq!((back.fetched_ms, back.source, back.lat, back.lon), (s.fetched_ms, s.source, 6017, 2494));
        assert_eq!(serde_json::to_string(&*back.report).unwrap(), serde_json::to_string(&*s.report).unwrap());
        assert!(Stored::decode(&b[..b.len() - 1]).is_err());
    }
}
