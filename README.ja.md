# Taiwan Visitor Portal — 日本語

[繁體中文](README.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

> これは拡充した要約です。完全な仕様は繁体字中国語／英語 README が正本です。

![Screenshot](docs/screenshot.png)

## 概要

台湾訪問者向け交通、言語、緊急、支払い、GIS統合入口。

Creator: HHHuang · License: MIT · Rust

## 主な機能

- Six-language switchable catalogue and offline phrasebook
- Visitor GIS: police, sights, stations, rentals and restaurants
- Emergency card; no passport, card or booking data collected

## 静的ホスト型デモ

[静的ホスト型デモ](https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-visitor-portal) — 合成サンプル出力とスクリーンショットを確認できます。バックエンドやライブデータは接続されていません。

## ローカル実行

```sh
git clone https://github.com/thorughbred78ai-svg/taiwan-visitor-portal
cd taiwan-visitor-portal
cargo run --release
# http://127.0.0.1:8939
```

## セキュリティと制限

- 既定では 127.0.0.1 にバインドします。外部公開前に認証、TLS、権限確認が必要です。
- 機密情報や個人情報を入力しないでください。
- cannot_judge は安全を意味しません。専門家／人間の最終判断が必要です。

## リンク

- [Demo guide](docs/DEMO.md)
- [API](docs/API.md)
- [Security](SECURITY.md)
- [Showcase](https://thorughbred78ai-svg.github.io/)
