# Taiwan Visitor Portal — Français

[繁體中文](README.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

> Résumé enrichi. Le README en chinois traditionnel / anglais reste la référence complète.

![Screenshot](docs/screenshot.png)

## Présentation

Transport, langue, urgence, paiement et SIG pour les visiteurs de Taïwan.

Creator: HHHuang · License: MIT · Rust

## Fonctions principales

- Six-language switchable catalogue and offline phrasebook
- Visitor GIS: police, sights, stations, rentals and restaurants
- Emergency card; no passport, card or booking data collected

## Démo hébergée statique

[Démo hébergée statique](https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-visitor-portal) — Consultez une sortie synthétique et une capture. Aucun backend ni donnée en direct n’est connecté.

## Exécution locale

```sh
git clone https://github.com/thorughbred78ai-svg/taiwan-visitor-portal
cd taiwan-visitor-portal
cargo run --release
# http://127.0.0.1:8939
```

## Sécurité et limites

- Écoute sur 127.0.0.1 par défaut. Authentification, TLS et revue des droits avant exposition externe.
- Ne saisissez aucune donnée confidentielle ou personnelle.
- cannot_judge ne signifie pas sûr. Un jugement professionnel / humain final est requis.

## Liens

- [Demo guide](docs/DEMO.md)
- [API](docs/API.md)
- [Security](SECURITY.md)
- [Showcase](https://thorughbred78ai-svg.github.io/)
