//! Météo : Open-Meteo, sans compte. Ville choisie, sinon position approximative de la connexion (ipwho.is), comme AyBar 1.
use super::http::{enc, url};
use crate::core::{config::City, time::Day, weather::{Hour, Sky, Weather}};
use serde_json::Value;

/// `AYBAR_METEO` : faux serveur des essais.
fn json(host: &str, path: &str) -> Option<Value> {
    let base = std::env::var("AYBAR_METEO").unwrap_or(format!("https://{host}"));
    url("GET", &format!("{base}{path}"), "", None).filter(|r| r.0 == 200).and_then(|r| serde_json::from_slice(&r.1).ok())
}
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
    parse(&json("api.open-meteo.com", &format!("/v1/forecast?latitude={:.3}&longitude={:.3}&current=temperature_2m,apparent_temperature,weather_code,is_day&hourly=temperature_2m,weather_code,is_day,precipitation_probability&minutely_15=precipitation&forecast_minutely_15=12&daily=temperature_2m_max,temperature_2m_min,weather_code,precipitation_probability_max,precipitation_sum,wind_speed_10m_max,wind_gusts_10m_max,uv_index_max,sunrise,sunset&timezone=auto&forecast_days=7", c.lat, c.lon))?)
}
fn parse(v: &Value) -> Option<Weather> {
    let c = &v["current"];
    let now = c["time"].as_str()?;
    let f = |v: &Value| v.as_f64().unwrap_or(0.) as f32;
    let (h, d) = (&v["hourly"], &v["daily"]);
    let date = |v: &Value| { let mut p = v.as_str()?.get(..10)?.split('-'); Day::new(p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?) };
    let clock = |v: &Value| v.as_str().and_then(|s| s.get(11..16)).unwrap_or("").to_string();
    // sans risque annoncé, le temps prévu décide
    let rain = |v: &Value, code: u32| v.as_u64().map_or(if code >= 51 { 100 } else { 0 }, |x| x as u32);
    let hour = |i: usize| { let code = h["weather_code"][i].as_u64()? as u32; Some(Hour { day: date(&h["time"][i])?, h: h["time"][i].as_str()?.get(11..13)?.parse().ok()?, temp: f(&h["temperature_2m"][i]), code, light: h["is_day"][i] != 0, rain: rain(&h["precipitation_probability"][i], code) }) };
    let day = |i: usize| { let code = d["weather_code"][i].as_u64()? as u32; Some(Sky { day: date(&d["time"][i])?, min: f(&d["temperature_2m_min"][i]), max: f(&d["temperature_2m_max"][i]), code, rain: rain(&d["precipitation_probability_max"][i], code), mm: f(&d["precipitation_sum"][i]), wind: f(&d["wind_speed_10m_max"][i]), gust: f(&d["wind_gusts_10m_max"][i]), uv: f(&d["uv_index_max"][i]), rise: clock(&d["sunrise"][i]), set: clock(&d["sunset"][i]) }) };
    let times = h["time"].as_array()?;
    let from = times.iter().position(|t| t.as_str().is_some_and(|t| t > now))?;
    let min = |t: &str| Some(t.get(11..13)?.parse::<i32>().ok()? * 60 + t.get(14..16)?.parse::<i32>().ok()?);
    let q = &v["minutely_15"];
    let next = q["time"].as_array().and_then(|l| l.iter().position(|t| t.as_str().is_some_and(|t| t > now)));
    let near = next.map_or(vec![], |i| q["precipitation"].as_array().into_iter().flatten().skip(i).take(8).map(f).collect());
    let first = next.and_then(|i| Some((min(q["time"][i].as_str()?)? - min(now)?).rem_euclid(1440) as u32)).unwrap_or(0);
    Some(Weather { near, first, temp: f(&c["temperature_2m"]), feels: f(&c["apparent_temperature"]), code: c["weather_code"].as_u64()? as u32, day: c["is_day"] != 0, hours: (from..times.len()).filter_map(hour).collect(), days: (0..7).filter_map(day).collect() })
}
#[cfg(test)]
mod tests {
    #[test]
    fn reponse() {
        let v = serde_json::json!({ "current": { "time": "2026-12-28T14:30", "temperature_2m": 7.4, "apparent_temperature": 4.1, "weather_code": 61, "is_day": 1 },
            "hourly": { "time": ["2026-12-28T14:00", "2026-12-28T15:00", "2026-12-28T16:00"], "temperature_2m": [7., 8., 6.], "weather_code": [1, 2, 3], "is_day": [1, 1, 0], "precipitation_probability": [0, 40, null] }, "minutely_15": { "time": ["2026-12-28T14:30", "2026-12-28T14:45", "2026-12-28T15:00"], "precipitation": [0, 0, 0.6] }, "daily": { "time": ["2026-12-28"], "temperature_2m_max": [9.], "temperature_2m_min": [2.], "weather_code": [61], "sunrise": ["2026-12-28T08:22"] } });
        let w = super::parse(&v).unwrap();
        assert_eq!((w.hours[0].h, w.hours[0].temp, w.hours[0].rain, w.hours[1].light, w.hours.len(), w.code), (15, 8., 40, false, 2, 61));
        assert_eq!((w.near.len(), w.first), (2, 15));
        assert_eq!((w.days.len(), w.days[0].rise.as_str(), w.days[0].rain), (1, "08:22", 100));
    }
}
