<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="assets/eon-logo-dark.svg">
    <img src="assets/eon-logo.svg" alt="Eon logo" width="180">
  </picture>
</p>

<h1 align="center">Eon</h1>

<p align="center">
  <a href="README.md">English</a> | <a href="README.ko.md">한국어</a> | <a href="README.zh-CN.md">简体中文</a> | <b>日本語</b>
</p>

<p align="center">
  <a href="https://github.com/sjkim1127/Eon/actions/workflows/ci.yml"><img src="https://github.com/sjkim1127/Eon/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/eon-cli"><img src="https://img.shields.io/crates/v/eon-cli.svg" alt="crates.io"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License"></a>
</p>

> この文書は [README.md](README.md) の翻訳です。内容が異なる場合は英語版が優先します。

**Eon** は、伝統的な命術・占星術を計算する決定論的（deterministic）なエンジンで、純粋な Rust で書かれています。
コマンドラインツール（`eon`）と **Model Context Protocol (MCP)** サーバーを提供するので、LLM や AI agent は
命式やチャートを推測するのではなく、計算された結果を解釈できます。

## 計算できるもの

| 体系 | 主な内容 |
|---|---|
| **四柱推命 (BaZi)** | 四柱、蔵干、身強・身弱、格局、用神と調候、大運と小運、神殺 |
| **インド占星術 (Jyotish)** | 分割図、Shadbala、Ashtakavarga、dasha、yoga、Tajika、KP、panchanga |
| **西洋占星術** | トロピカル・サイデリアルのチャート、10 種のハウス分割、アスペクトと複合配置、トランジット、リターン、日食・月食 |
| **紫微斗数** | 十二宮、十四主星、四化、大限・流年などの運限 |
| **奇門遁甲** | 時盤・日盤・月盤・年盤、八門、九星、八神、格局 |
| **数秘術** | Pythagorean と Chaldean の数、周期、pinnacle、letter transit |

このほか、**大六壬**、梅花心易と六爻を含む**周易**の占筮、2 人の比較、択日、日の出・月の出、
韓国と中国の旧暦変換に対応しています。

- **決定論的**: 同じ入力には常に同じ結果を返します。
- **オフライン**: 天体暦、タイムゾーンデータ、34,520 地点のデータベースを内蔵しています。
- **占断ではなく計算**: 2 人の比較は両チャートに現れる事柄を列挙します。インド占星術の
  Ashtakoota（36 点）を除き、点数も判定も出しません。

## クイックスタート

```bash
cargo install eon-cli   # Rust 1.88 以降
```

```bash
# 6 つの体系をまとめて計算し、そのまま LLM に渡せるレポートを出力
eon analyze --birth "1990-05-15 10:30" --gender m --city seoul

# JSON または Markdown のレポート
eon analyze --birth "1990-05-15 10:30" --gender m -f json
eon analyze --birth "1990-05-15 10:30" --gender m -f markdown

# 1 つの体系だけ
eon saju --birth "1990-05-15 10:30" --gender m -f text
eon western --birth "1990-05-15 10:30" --city "New York" -f text

# 2 人の比較
eon compat --birth "1990-05-15 10:30" --gender m \
           --partner-birth "1992-08-20 18:45" --partner-gender f -f text
```

時刻は出生地の現地時刻です（既定値: ソウル）。日本で生まれた場合は `--city Tokyo` などを指定してください。
`--lunar` は旧暦の日付を受け付けます。旧暦の既定は韓国暦で、`--lunar-calendar chinese` で中国暦になります。
`--no-handbook` を付けると `analyze` と `prompt` から解釈の手引きが省かれ、レポートが大幅に短くなります。

## AI agent から使う

クライアントの MCP 設定（例: `claude_desktop_config.json`）に Eon を追加します。

```json
{
  "mcpServers": {
    "eon": {
      "command": "eon",
      "args": ["mcp"]
    }
  }
}
```

または、prompt を生成して任意の LLM ツールにパイプで渡します。

```bash
eon prompt --birth "1990-05-15 10:30" --system
```

## ドキュメント

詳細なドキュメントは英語です。

| 文書 | 内容 |
|---|---|
| [CLI Reference](docs/CLI.md) | すべてのコマンドとオプション、暦とタイムゾーン |
| [MCP Server](docs/MCP.md) | ツール、パラメータ、プロトコルの版 |
| [Library Guide](docs/LIBRARY.md) | アーキテクチャ、crate、Rust からの利用 |
| [Calculation Rules](docs/CALCULATION.md) | 計算方法、典拠、既知の制限 |
| [Changelog](CHANGELOG.md) | リリース履歴。メジャーバージョンでは計算結果が変わることがあります |

## コントリビューション

開発手順と品質基準は [CONTRIBUTING.md](CONTRIBUTING.md)、脆弱性の報告は [SECURITY.md](SECURITY.md) を参照してください。

## 免責事項とライセンス

Eon は象徴的な規則体系を研究するための実験的なエンジニアリング基盤です。出力は伝統的な規則を
決定論的に適用した結果であり、科学・医療・法律・心理・金融に関する助言ではありません。

[MIT License](LICENSE) で提供します。サードパーティのコンポーネントとその表示（Apache-2.0 の `xalen-ephem`
天体暦など）は [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) にあります。1885–2099 年の範囲外の冥王星は
JPL DE441 天体暦に当てはめた値です（Park et al., *The Astronomical Journal* 161:105, 2021,
[doi:10.3847/1538-3881/abd414](https://doi.org/10.3847/1538-3881/abd414)）。
