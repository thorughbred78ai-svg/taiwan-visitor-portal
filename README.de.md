# Taiwan Visitor Portal — Deutsch

[繁體中文](README.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

> Erweiterte Zusammenfassung. Die README auf traditionellem Chinesisch / Englisch ist die vollständige Referenz.

![Screenshot](docs/screenshot.png)

## Überblick

Verkehr, Sprache, Notfall, Zahlung und GIS für Taiwan-Besucher.

Creator: HHHuang · License: MIT · Rust

## Hauptfunktionen

- Six-language switchable catalogue and offline phrasebook
- Visitor GIS: police, sights, stations, rentals and restaurants
- Emergency card; no passport, card or booking data collected

## Statische gehostete Demo

[Statische gehostete Demo](https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-visitor-portal) — Synthetische Beispielausgabe und Screenshot ansehen. Kein Backend und keine Live-Daten sind verbunden.

## Lokal ausführen

```sh
git clone https://github.com/thorughbred78ai-svg/taiwan-visitor-portal
cd taiwan-visitor-portal
cargo run --release
# http://127.0.0.1:8939
```

## Sicherheit und Grenzen

- Bindet standardmäßig an 127.0.0.1. Vor externer Bereitstellung Authentifizierung, TLS und Rechteprüfung erforderlich.
- Keine vertraulichen oder personenbezogenen Daten eingeben.
- cannot_judge bedeutet nicht sicher. Professionelle / menschliche Endentscheidung ist erforderlich.

## Links

- [Demo guide](docs/DEMO.md)
- [API](docs/API.md)
- [Security](SECURITY.md)
- [Showcase](https://thorughbred78ai-svg.github.io/)
