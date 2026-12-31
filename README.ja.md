# Taiwan Water Hub — 日本語

[繁體中文](README.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

> これは拡充した要約です。完全な仕様は繁体字中国語／英語 README が正本です。

![Screenshot](docs/screenshot.png)

## 概要

台湾の水資源16カテゴリ、時系列、指標、出典カタログ。

Creator: HHHuang · License: MIT · Rust

## 主な機能

- MapLibre map with search, statistics and CSV export
- OGC Features, WFS, WMS, STAC, PMTiles and GeoParquet
- Evidence, datum and unit metadata; gaps are cannot_judge

## 静的ホスト型デモ

[静的ホスト型デモ](https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-water-hub) — 合成サンプル出力とスクリーンショットを確認できます。バックエンドやライブデータは接続されていません。

## ローカル実行

```sh
git clone https://github.com/thorughbred78ai-svg/taiwan-water-hub
cd taiwan-water-hub
cargo run --release
# http://127.0.0.1:8936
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
