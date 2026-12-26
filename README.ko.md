<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="assets/eon-logo-dark.svg">
    <img src="assets/eon-logo.svg" alt="Eon logo" width="180">
  </picture>
</p>

<h1 align="center">Eon</h1>

<p align="center">
  <a href="README.md">English</a> | <b>한국어</b> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <a href="https://github.com/sjkim1127/Eon/actions/workflows/ci.yml"><img src="https://github.com/sjkim1127/Eon/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/eon-cli"><img src="https://img.shields.io/crates/v/eon-cli.svg" alt="crates.io"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License"></a>
</p>

> 이 문서는 [README.md](README.md)의 번역본입니다. 내용이 다르면 영어 원본이 우선합니다.

**Eon**은 전통 명리·점성 체계를 계산하는 결정론적(deterministic) 엔진으로, 순수 Rust로 작성했습니다.
command-line 도구(`eon`)와 **Model Context Protocol (MCP)** server를 제공하므로, LLM과 AI agent는
명식이나 chart를 추측하지 않고 계산된 결과를 해석할 수 있습니다.

## 계산하는 것

| 체계 | 주요 내용 |
|---|---|
| **사주 (四柱 / BaZi)** | 사주 원국, 지장간, 신강약, 格局, 用神과 調候, 대운과 소운, 神煞 |
| **Vedic 점성술 (Jyotish)** | Varga chart, Shadbala, Ashtakavarga, dasha, yoga, Tajika, KP, panchanga |
| **서양 점성술** | Tropical·sidereal chart, house system 10종, aspect와 pattern, transit, return, 일식·월식 |
| **자미두수 (紫微斗數)** | 12궁, 14주성, 사화, 대한·유년 등 운한 |
| **기문둔갑 (奇門遁甲)** | 시가·일가·월가·연가 기문, 팔문, 구성, 팔신, 格局 |
| **수비학 (Numerology)** | Pythagorean·Chaldean 수, 주기, pinnacle, letter transit |

그 밖에 **대육임(大六壬)**, 梅花易數와 六爻를 포함한 **주역(周易)** 점, 두 사람 비교, 택일(擇日),
일출·월출, 한국·중국 음력 변환을 지원합니다.

- **결정론적**: 입력이 같으면 결과도 항상 같습니다.
- **Offline**: 천문력, time zone 데이터, 34,520개 지명 database가 내장되어 있습니다.
- **점을 치는 것이 아니라 계산합니다**: 두 사람 비교는 두 chart에 나타나는 것을 나열합니다. Vedic
  Ashtakoota(36점)를 빼면 점수나 판정을 내지 않습니다.

## 빠른 시작

```bash
cargo install eon-cli   # Rust 1.88 이상
```

```bash
# 6개 체계를 한 번에 계산해 LLM에 바로 넘길 report
eon analyze --birth "1990-05-15 10:30" --gender m --city seoul

# JSON 또는 Markdown report
eon analyze --birth "1990-05-15 10:30" --gender m -f json
eon analyze --birth "1990-05-15 10:30" --gender m -f markdown

# 체계 하나만
eon saju --birth "1990-05-15 10:30" --gender m -f text
eon western --birth "1990-05-15 10:30" --city "New York" -f text

# 두 사람 비교
eon compat --birth "1990-05-15 10:30" --gender m \
           --partner-birth "1992-08-20 18:45" --partner-gender f -f text
```

시각은 출생지 현지 시각입니다(기본값: Seoul). 음력 날짜는 `--lunar`로 입력합니다.
`--no-handbook`을 붙이면 `analyze`와 `prompt`에서 해석 지침을 빼서 report가 훨씬 짧아집니다.

## AI agent에서 사용하기

사용하는 client의 MCP 설정(예: `claude_desktop_config.json`)에 Eon을 추가합니다.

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

또는 prompt를 생성해 원하는 LLM 도구에 pipe로 넘깁니다.

```bash
eon prompt --birth "1990-05-15 10:30" --system
```

## 문서

상세 문서는 영어로 제공합니다.

| 문서 | 내용 |
|---|---|
| [CLI Reference](docs/CLI.md) | 모든 command와 option, 달력과 time zone |
| [MCP Server](docs/MCP.md) | tool, parameter, protocol revision |
| [Library Guide](docs/LIBRARY.md) | architecture, crate, Rust에서 사용하기 |
| [Calculation Rules](docs/CALCULATION.md) | 계산 방법, 출처, 알려진 한계 |
| [Changelog](CHANGELOG.md) | release 이력. major version에서는 계산 결과가 달라질 수 있습니다 |

## 기여

작업 절차와 품질 기준은 [CONTRIBUTING.md](CONTRIBUTING.md)를, 취약점 신고는
[SECURITY.md](SECURITY.md)를 보세요.

## 면책 및 License

Eon은 상징적 규칙 체계를 연구하기 위한 실험적 engineering platform입니다. 출력은 전통 규칙을
결정론적으로 적용한 결과이며, 과학·의료·법률·심리·재무에 관한 조언이 아닙니다.

[MIT License](LICENSE)를 따릅니다. third-party 구성요소와 그 고지(Apache-2.0 `xalen-ephem` 천문력 등)는
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)에 있습니다. 1885–2099년 밖의 Pluto는 JPL DE441
천문력(Park et al., *The Astronomical Journal* 161:105, 2021,
[doi:10.3847/1538-3881/abd414](https://doi.org/10.3847/1538-3881/abd414))에 맞춘 값입니다.
