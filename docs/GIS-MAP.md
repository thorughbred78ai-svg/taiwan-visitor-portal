# Visitor GIS Map / 旅客 GIS 圖台

Creator: HHHuang · License: MIT · Port: 8939

## English
One switchable map for international visitors: police stations, tourist
attractions, visitor centers, restaurants, MRT stations, bus stops, HSR
stations, TRA stations, bike rental, car/scooter rental, and recommended
sights. City presets (Taipei, Taoyuan, Taichung, Tainan, Kaohsiung, Hualien,
Yilan, Chiayi), drag to pan, zoom buttons / double-click, category toggles,
keyword filter, marker popup and place list. Six-language UI
(zh-TW/en/ja/ko/fr/de); place names come from OpenStreetMap (name:en shown
when available).

Data: OpenStreetMap via the Overpass API, ODbL — attribution
"© OpenStreetMap contributors" is shown on the map and in API responses.
Tiles: tile.openstreetmap.org. Evidence class: `registry`.

API:
- `GET /api/gis/categories` — whitelisted categories with notes.
- `GET /api/gis/places?category=police&bbox=south,west,north,east&limit=100`
- `GET /api/gis/places?...&format=geojson` — GeoJSON FeatureCollection.

Security-first: fixed upstream URL only; category is a whitelist and bbox is
validated numbers inside Taiwan (span ≤ 0.6°) — no user string reaches the
query (no SSRF/injection). curl subprocess with hard timeout; fixed public Overpass instance (overpass-api.de; single instance to avoid extending 429 penalties), 10-minute in-memory cache. No geolocation
is collected and no personal data is sent upstream (only bbox + category).
Upstream failure returns `cannot_judge` (502), never an empty "safe" result.

Honest limits (`cannot_judge`, never fabricated):
- "Famous" restaurant ranking: no authoritative rating source — restaurants
  are shown without fame ranking.
- Foreign-language car/scooter rental service and licence requirements vary
  by shop — confirm with the operator before renting.
- "Recommended" sights use `tourism=attraction` with a wikidata tag as a
  reference proxy, not an official ranking or endorsement.
- OSM data may be incomplete or outdated; missing data does not mean a place
  does not exist or is safe. Opening hours, schedules and fares: official /
  operator sites prevail. Emergency: dial 110 / 119 directly.

## 繁體中文
國外旅客一張圖切換查詢：警察局／派出所、觀光旅遊景點、旅遊服務站、餐飲店、
捷運站、公車站、高鐵站、台鐵站、自行車租借站、汽機車租借、推薦景點。
城市預設、拖曳平移、縮放、類別切換、關鍵字篩選、標記彈窗與清單；六語介面。

資料來源 OpenStreetMap（Overpass API，ODbL，須標示 © OpenStreetMap
contributors）；證據標示 registry。資安第一：上游網址固定、類別白名單、
bbox 數值驗證（台灣範圍、跨度 ≤0.6°），使用者字串不進查詢；不蒐集定位、
不送個資；上游失敗回 cannot_judge，不回空結果假裝安全。

誠實限制：「知名餐飲」無權威評分不排名；外語租借服務與駕照要求逐店確認；
「推薦景點」以具 wikidata 標籤景點為參考代理，非官方排名。圖資可能缺漏
或過期，缺漏不代表不存在或安全；營業、班次、票價以官方／業者為準；
緊急請直接撥 110／119。
