// Visitor GIS map data. Creator: HHHuang. License: MIT.
//
// Data: OpenStreetMap via Overpass API (ODbL, attribution required).
// SECURITY-FIRST design:
//   - fixed upstream URL only; category is a whitelist, bbox is validated
//     numbers — no user string ever reaches the query (no SSRF / injection)
//   - curl subprocess with hard timeout; no personal data is sent upstream
//     (only the map bbox + category), no geolocation is collected
//   - upstream failure returns cannot_judge, never an empty "safe" result
//   - "famous" restaurants / foreign-language rental service / recommended
//     attractions have no authoritative rating source here: labelled
//     cannot_judge instead of fabricated rankings.
use serde::Serialize;

pub struct Category {
    pub id: &'static str,
    pub label_zh: &'static str,
    pub label_en: &'static str,
    pub icon: &'static str,
    pub ql: &'static str,
    pub note_zh: &'static str,
}

pub const CATEGORIES: &[Category] = &[
    Category { id: "police", label_zh: "警察局／派出所", label_en: "Police stations", icon: "🚓",
        ql: "nwr[amenity=police]", note_zh: "緊急請直接撥110，本圖台不代報案" },
    Category { id: "attraction", label_zh: "觀光旅遊景點", label_en: "Tourist attractions", icon: "🏞",
        ql: "nwr[tourism~\"^(attraction|museum|zoo|theme_park|viewpoint|gallery|aquarium)$\"]",
        note_zh: "開放時間與門票以景點官方公告為準" },
    Category { id: "visitor_center", label_zh: "旅遊服務站／遊客中心", label_en: "Visitor centers", icon: "ℹ",
        ql: "nwr[tourism=information][information=office]", note_zh: "服務語言與時間以現場公告為準" },
    Category { id: "restaurant", label_zh: "餐飲店", label_en: "Restaurants", icon: "🍜",
        ql: "nwr[amenity=restaurant]",
        note_zh: "無權威評分來源，「知名」程度 cannot_judge，不假造排名" },
    Category { id: "mrt", label_zh: "捷運站", label_en: "Metro (MRT) stations", icon: "🚇",
        ql: "nwr[railway=station][station=subway]", note_zh: "班次與末班車以捷運業者官網為準" },
    Category { id: "bus_stop", label_zh: "公車站", label_en: "Bus stops", icon: "🚌",
        ql: "nwr[highway=bus_stop]", note_zh: "即時到站以業者系統為準，缺資料=cannot_judge" },
    Category { id: "hsr", label_zh: "高鐵站", label_en: "High Speed Rail stations", icon: "🚄",
        ql: "nwr[railway=station][network=\"台灣高鐵\"]", note_zh: "班次票價以台灣高鐵官網為準" },
    Category { id: "tra", label_zh: "台鐵站", label_en: "Taiwan Railway stations", icon: "🚆",
        ql: "nwr[railway=station][network~\"^(臺鐵|台鐵)$\"]",
        note_zh: "班次與誤點以台鐵官網為準" },
    Category { id: "bike_rental", label_zh: "自行車租借站", label_en: "Bike rental stations", icon: "🚲",
        ql: "nwr[amenity=bicycle_rental]", note_zh: "可借車輛數即時變動，以業者系統為準" },
    Category { id: "vehicle_rental", label_zh: "汽機車租借", label_en: "Car / scooter rental", icon: "🚗",
        ql: "(nwr[amenity=car_rental]{bbox};nwr[amenity=motorcycle_rental]{bbox};nwr[shop=motorcycle][rental=yes]{bbox};)",
        note_zh: "外語服務與駕照要求逐店不同，cannot_judge，租借前先向業者確認" },
    Category { id: "recommended", label_zh: "國外旅客推薦景點", label_en: "Recommended for international visitors", icon: "⭐",
        ql: "nwr[tourism=attraction][wikidata]",
        note_zh: "以具維基資料（wikidata）景點為參考代理，非官方排名或推薦保證" },
];

pub fn category(id: &str) -> Option<&'static Category> {
    CATEGORIES.iter().find(|c| c.id == id)
}

/// Validate "south,west,north,east" inside Taiwan extent, capped span so a
/// single request cannot hammer the public Overpass instance.
pub fn parse_bbox(s: &str) -> Option<(f64, f64, f64, f64)> {
    let p: Vec<f64> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if p.len() != 4 || p.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let (south, west, north, east) = (p[0], p[1], p[2], p[3]);
    if !(21.5..=26.5).contains(&south) || !(21.5..=26.5).contains(&north)
        || !(119.0..=122.6).contains(&west) || !(119.0..=122.6).contains(&east)
        || north <= south || east <= west
        || north - south > 0.6 || east - west > 0.6
    {
        return None;
    }
    Some((south, west, north, east))
}

pub fn build_query(cat: &Category, bbox: (f64, f64, f64, f64), limit: usize) -> String {
    let (s, w, n, e) = bbox;
    // Only whitelisted QL + formatted numbers: no user string interpolation.
    let bb = format!("({s:.6},{w:.6},{n:.6},{e:.6})");
    let body = if cat.ql.contains("{bbox}") {
        cat.ql.replace("{bbox}", &bb)
    } else {
        format!("{}{}", cat.ql, bb)
    };
    format!("[out:json][timeout:10];{body};out center {};", limit.clamp(1, 200))
}

#[derive(Clone, Serialize)]
pub struct Place {
    pub id: String,
    pub category: &'static str,
    pub name: String,
    pub name_en: Option<String>,
    pub lat: f64,
    pub lon: f64,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub opening_hours: Option<String>,
    pub website: Option<String>,
    pub operator: Option<String>,
    pub evidence: &'static str,
}

fn tag<'a>(tags: &'a serde_json::Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|k| tags.get(k).and_then(|v| v.as_str()))
        .map(|s| s.chars().take(200).collect())
}

pub fn parse_places(cat: &Category, v: &serde_json::Value) -> Vec<Place> {
    let mut out = Vec::new();
    let Some(elements) = v.get("elements").and_then(|e| e.as_array()) else {
        return out;
    };
    for el in elements {
        let lat = el.get("lat").and_then(|x| x.as_f64())
            .or_else(|| el.pointer("/center/lat").and_then(|x| x.as_f64()));
        let lon = el.get("lon").and_then(|x| x.as_f64())
            .or_else(|| el.pointer("/center/lon").and_then(|x| x.as_f64()));
        let (Some(lat), Some(lon)) = (lat, lon) else { continue };
        let tags = el.get("tags").cloned().unwrap_or(serde_json::json!({}));
        let name = tag(&tags, &["name:zh", "name", "name:en"])
            .unwrap_or_else(|| cat.label_zh.to_string());
        // Only https websites are passed through to the UI.
        let website = tag(&tags, &["website", "contact:website"])
            .filter(|u| u.starts_with("https://"));
        out.push(Place {
            id: format!("{}-{}", el.get("type").and_then(|t| t.as_str()).unwrap_or("node"),
                        el.get("id").and_then(|i| i.as_i64()).unwrap_or(0)),
            category: cat.id,
            name,
            name_en: tag(&tags, &["name:en"]),
            lat, lon,
            address: tag(&tags, &["addr:full"]),
            phone: tag(&tags, &["phone", "contact:phone"]),
            opening_hours: tag(&tags, &["opening_hours"]),
            website,
            operator: tag(&tags, &["operator", "network", "brand"]),
            evidence: "registry",
        });
    }
    out
}

/// Fetch from the fixed Overpass endpoint. Err = cannot_judge (never empty-ok).
pub async fn fetch_places(cat: &'static Category, bbox: (f64, f64, f64, f64), limit: usize)
    -> Result<(Vec<Place>, Option<String>), String>
{
    // 10-minute in-memory cache: polite to the public Overpass instance
    // (429 observed under repeated queries) and faster for visitors.
    static CACHE: std::sync::Mutex<Option<std::collections::HashMap<String, (std::time::Instant, Vec<Place>, Option<String>)>>> =
        std::sync::Mutex::new(None);
    let key = format!("{}:{:.4},{:.4},{:.4},{:.4}:{}", cat.id, bbox.0, bbox.1, bbox.2, bbox.3, limit);
    if let Ok(mut guard) = CACHE.lock() {
        let map = guard.get_or_insert_with(Default::default);
        if let Some((at, places, ts)) = map.get(&key) {
            if at.elapsed() < std::time::Duration::from_secs(600) {
                return Ok((places.clone(), ts.clone()));
            }
        }
    }
    let query = build_query(cat, bbox, limit);
    // Fixed public Overpass instances only (no user-supplied URL): primary
    // hard timeout.
    // 429/busy = cannot_judge, never an empty result.
    // Single primary instance: hitting several public instances in a row
    // after a 429 extends the upstream penalty; fail honest instead.
    const ENDPOINTS: [&str; 1] = ["https://overpass-api.de/api/interpreter"];
    let mut last_err = String::from("no upstream tried");
    let mut parsed: Option<serde_json::Value> = None;
    for url in ENDPOINTS {
        let output = tokio::time::timeout(
            std::time::Duration::from_secs(28),
            tokio::process::Command::new("curl")
                .args(["-sS", "-m", "25", "--fail",
                       "-A", "taiwan-visitor-portal/0.1 (HHHuang, MIT)",
                       "--data-urlencode", &format!("data={query}"),
                       url])
                .output(),
        ).await;
        match output {
            Ok(Ok(o)) if o.status.success() => {
                match serde_json::from_slice::<serde_json::Value>(&o.stdout) {
                    Ok(v) if v.get("elements").is_some() => { parsed = Some(v); break; }
                    _ => last_err = format!("{url}: invalid json"),
                }
            }
            Ok(Ok(o)) => last_err = format!("{url}: http/curl failure ({})", o.status),
            Ok(Err(e)) => last_err = format!("{url}: spawn {e}"),
            Err(_) => last_err = format!("{url}: timeout"),
        }
    }
    let v = parsed.ok_or(last_err)?;
    let ts = v.pointer("/osm3s/timestamp_osm_base")
        .and_then(|t| t.as_str()).map(|s| s.to_string());
    let places = parse_places(cat, &v);
    if let Ok(mut guard) = CACHE.lock() {
        let map = guard.get_or_insert_with(Default::default);
        if map.len() > 128 { map.clear(); }
        map.insert(key, (std::time::Instant::now(), places.clone(), ts.clone()));
    }
    Ok((places, ts))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn categories_cover_visitor_needs() {
        for id in ["police","attraction","visitor_center","restaurant","mrt",
                   "bus_stop","hsr","tra","bike_rental","vehicle_rental","recommended"] {
            assert!(category(id).is_some(), "{id}");
        }
        assert!(category("x;out;").is_none());
    }
    #[test]
    fn bbox_validation() {
        assert!(parse_bbox("25.03,121.50,25.06,121.55").is_some());
        assert!(parse_bbox("0,0,1,1").is_none());               // outside Taiwan
        assert!(parse_bbox("21.6,119.1,26.4,122.5").is_none()); // span too large
        assert!(parse_bbox("25.06,121.55,25.03,121.50").is_none()); // inverted
        assert!(parse_bbox("a,b,c,d").is_none());
    }
    #[test]
    fn query_is_whitelist_only() {
        let q = build_query(category("police").unwrap(), (25.03, 121.5, 25.06, 121.55), 999);
        assert!(q.contains("amenity=police") && q.ends_with("out center 200;"));
    }
    #[test]
    fn parse_sample() {
        let v = serde_json::json!({"elements":[
            {"type":"node","id":1,"lat":25.04,"lon":121.54,
             "tags":{"name":"長安東路派出所","name:en":"Chang'an East Rd Police Station",
                     "phone":"+886 2 2771 1932","website":"http://insecure.example"}},
            {"type":"way","id":2,"center":{"lat":25.05,"lon":121.55},"tags":{}}]});
        let p = parse_places(category("police").unwrap(), &v);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].name_en.as_deref(), Some("Chang'an East Rd Police Station"));
        assert!(p[0].website.is_none()); // http website dropped
        assert_eq!(p[1].lat, 25.05);
    }
}
