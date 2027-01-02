# Taiwan Visitor Portal / 台灣旅客整合服務平台

## Docker (one command)

```bash
docker run --rm -p 127.0.0.1:8939:8939 ghcr.io/thorughbred78ai-svg/taiwan-visitor-portal:latest
# then open http://127.0.0.1:8939/
```

Or build locally: `docker compose up --build`. The container binds
`0.0.0.0:8939` internally; the example publishes on loopback only.
This service has no login by default — do not expose it to the public
internet without a reverse proxy / access control. Docker 一鍵啟動如上；
預設僅綁本機，對外暴露前請加存取控制。


Creator: **HHHuang** · License: MIT OR Apache-2.0 · Port: `127.0.0.1:8939` · Version: 0.1.0

<!-- hh-flagship-demo-v1 -->
> **Static hosted demo:** [https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-visitor-portal](https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-visitor-portal) — screenshot + synthetic sample output, no backend/live data. **Local trial:** `cargo run --release` → http://127.0.0.1:8939

**Taiwan Visitor Portal** is a Rust MIT travel hub for international visitors to Taiwan: transport, offline translation phrases, emergency card, payment guidance and an OpenStreetMap visitor GIS map.

[繁體中文](README.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

![Screenshot](docs/screenshot.png)

## Use cases / When to use

- Plan arrival, transport and payment basics for a Taiwan trip in one place.
- Use offline phrases and an emergency card while travelling.
- Find visitor services on a GIS map (police, sights, stations, rentals).

Not for: Not an official tourism authority service; schedules, prices and rental availability must be confirmed with operators, and rate-limited data is cannot_judge.

## Architecture

![Taiwan Visitor Portal architecture: international visitors use a Rust hub for transport, language, emergency, payment and weather with an offline phrasebook and an OpenStreetMap visitor GIS map, linking out to official or operator sites and direct emergency numbers.](docs/architecture.png)

<details>
<summary>Architecture diagram source (Mermaid)</summary>

```mermaid
flowchart LR
  VISITOR[International visitor] --> HUB[Rust axum hub]
  HUB --> GIS[Visitor GIS map: OpenStreetMap ODbL]
  HUB --> OFFICIAL[Official / operator links]
  HUB --> EMERG[Emergency: 110 / 119 / 112]
```

</details>


One switchable hub for international visitors to Taiwan: **transport,
language, emergency, payment, arrival/connectivity, weather, explore** —
official/operator links, offline phrasebook (zh/en/ja/ko), emergency card,
currency calculator with a user-supplied rate, a local-only itinerary, and a
**visitor GIS map** (police, attractions, visitor centers, restaurants,
MRT/bus/HSR/TRA stations, bike & vehicle rental, recommended sights;
OpenStreetMap ODbL, see `docs/GIS-MAP.md`).

國際旅客一站切換：交通、翻譯、緊急、支付、入境通訊、天氣警戒、景點住宿；
官方／業者連結、離線常用語（中英日韓）、緊急卡、匯率計算（使用者匯率）、
本機行程清單，以及旅客 GIS 圖台（警察局、景點、旅遊服務站、餐飲、
捷運／公車／高鐵／台鐵站、自行車與汽機車租借、推薦景點；OpenStreetMap ODbL）。

## Security first / 資安第一

- No passport, credit-card, password or verification-code collection.
- No booking or payment on your behalf; book/pay only on official/operator sites.
- No fabricated live exchange rates, schedules or fares; missing data is
  `cannot_judge`, never "safe" or "free".
- Emergency: dial **110** (police) / **119** (fire & ambulance) / **112**
  directly; this portal does not place emergency calls.
- Binds `127.0.0.1` by default; external deployment requires authentication,
  TLS and a privacy review. Not an official government service.

## Run / 執行

```sh
cargo run --release   # http://127.0.0.1:8939
```

## API

`GET /api/catalog?q=&category=` · `GET /api/catalog/{id}` (similar) ·
`GET /api/checklist/{id}` · `GET /api/phrases?q=` · `GET /api/emergency` ·
`GET /api/currency?amount=&rate=` · `GET /api/security` ·
`GET /api/gis/categories` · `GET /api/gis/places?category=&bbox=` ·
`GET /api/ai/status` · `GET /api/evidence` · `GET /api/health`

See `docs/VISITOR-PORTAL.md`, `docs/DEMO.md`, `docs/API.md`, `SKILL.md`,
`mcp/README.md`, `telegram/README.md` (example only, not connected).

Flagship parity: Primer+Linear day/night, six-language partial UI,
local AI status card (qwen3.5:0.8b, think:false), evidence labels,
mimalloc, socket activation, hh-spec unified spec. Offline: the local
service and phrasebook work offline; official sites need connectivity.
