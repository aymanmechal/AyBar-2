//! Météo : Open-Meteo, sans compte. Ville choisie, sinon position approximative de la connexion (ipwho.is), comme AyBar 1.
use super::http::{enc, json};
use crate::{app::Weather, core::{config::City, time::Day}};
use serde_json::Value;

pub fn find(name: &str) -> Option<City> {
    if name.is_empty() {
        let v = json("ipwho.is", "/")?;
        return Some(City { name: v["city"].as_str()?.into(), lat: v["latitude"].as_f64()?, lon: v["longitude"].as_f64()? });
    }
    let v = json("geocoding-api.open-meteo.com", &format!("/v1/search?count=1&language=fr&name={}", enc(name)))?;
    let r = &v["results"][0];
    Some(City { name: r["name"].as_str()?.into(), lat: r["latitude"].as_f64()?, lon: r["longitude"].as_f64()? })
}
pub fn load(c: &City) -> Option<Weather> {
    parse(&json("api.open-meteo.com", &format!("/v1/forecast?latitude={:.3}&longitude={:.3}&current=temperature_2m,apparent_temperature,weather_code,is_day&hourly=temperature_2m,weather_code&daily=temperature_2m_max,temperature_2m_min,weather_code&timezone=auto&forecast_days=6", c.lat, c.lon))?)
}
fn parse(v: &Value) -> Option<Weather> {
    let c = &v["current"];
    let now = c["time"].as_str()?;
    let f = |v: &Value| v.as_f64().unwrap_or(0.) as f32;
    let (h, d) = (&v["hourly"], &v["daily"]);
    let from = h["time"].as_array()?.iter().position(|t| t.as_str().is_some_and(|t| t > now))?;
    let hour = |i: usize| Some((h["time"][i].as_str()?.get(11..13)?.parse().ok()?, f(&h["temperature_2m"][i]), h["weather_code"][i].as_u64()? as u32));
    let day = |i: usize| { let mut p = d["time"][i].as_str()?.split('-'); Some((Day::new(p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?)?, f(&d["temperature_2m_min"][i]), f(&d["temperature_2m_max"][i]), d["weather_code"][i].as_u64()? as u32)) };
    Some(Weather { temp: f(&c["temperature_2m"]), feels: f(&c["apparent_temperature"]), code: c["weather_code"].as_u64()? as u32, day: c["is_day"] != 0, hours: (from..from + 6).filter_map(hour).collect(), days: (0..6).filter_map(day).collect() })
}
#[cfg(test)]
mod tests {
    #[test]
    fn reponse() {
        let v = serde_json::json!({ "current": { "time": "2026-12-28T14:30", "temperature_2m": 7.4, "apparent_temperature": 4.1, "weather_code": 61, "is_day": 1 },
            "hourly": { "time": ["2026-12-28T14:00", "2026-12-28T15:00", "2026-12-28T16:00"], "temperature_2m": [7., 8., 6.], "weather_code": [1, 2, 3] }, "daily": { "time": ["2026-12-28"], "temperature_2m_max": [9.], "temperature_2m_min": [2.], "weather_code": [61] } });
        let w = super::parse(&v).unwrap();
        assert_eq!((w.hours[0], w.hours.len(), w.days.len(), w.code), ((15, 8., 2), 2, 1, 61));
    }
}
