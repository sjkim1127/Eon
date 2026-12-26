<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="assets/eon-logo-dark.svg">
    <img src="assets/eon-logo.svg" alt="Eon logo" width="180">
  </picture>
</p>

<h1 align="center">Eon</h1>

<p align="center">
  <a href="README.md">English</a> | <a href="README.ko.md">한국어</a> | <b>简体中文</b> | <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <a href="https://github.com/sjkim1127/Eon/actions/workflows/ci.yml"><img src="https://github.com/sjkim1127/Eon/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/eon-cli"><img src="https://img.shields.io/crates/v/eon-cli.svg" alt="crates.io"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License"></a>
</p>

> 本文是 [README.md](README.md) 的译文。如内容不一致，以英文原文为准。

**Eon** 是一个用纯 Rust 编写的传统命理与占星计算引擎，结果完全确定（deterministic）。
它提供命令行工具（`eon`）和 **Model Context Protocol (MCP)** 服务器，让 LLM 和 AI agent
解读计算出来的命盘，而不是凭空猜测。

## 计算内容

| 体系 | 主要内容 |
|---|---|
| **四柱八字** | 四柱、藏干、身强身弱、格局、用神与调候、大运与小运、神煞 |
| **吠陀占星 (Jyotish)** | 分盘、Shadbala、Ashtakavarga、dasha、yoga、Tajika、KP、panchanga |
| **西洋占星** | 回归与恒星黄道星盘、10 种分宫制、相位与格局、行运、返照、日月食 |
| **紫微斗数** | 十二宫、十四主星、四化、大限流年等运限 |
| **奇门遁甲** | 时家、日家、月家、年家奇门，八门、九星、八神、格局 |
| **数字命理** | Pythagorean 与 Chaldean 数字、周期、pinnacle、letter transit |

另外还支持**大六壬**、含梅花易数与六爻的**周易**起卦、两人对比、择日、日出月出时刻，以及韩国与中国农历换算。

- **确定性**：相同输入总是得到相同结果。
- **离线运行**：内置星历、时区数据和包含 34,520 个地点的数据库。
- **只做计算，不做断语**：两人对比只列出两张命盘呈现的内容；除吠陀 Ashtakoota（36 分）外，
  不给分数，也不下结论。

## 快速开始

```bash
cargo install eon-cli   # Rust 1.88 或更高版本
```

```bash
# 一次计算六种体系，生成可直接交给 LLM 的报告
eon analyze --birth "1990-05-15 10:30" --gender m --city seoul

# 输出 JSON 或 Markdown 报告
eon analyze --birth "1990-05-15 10:30" --gender m -f json
eon analyze --birth "1990-05-15 10:30" --gender m -f markdown

# 只计算一种体系
eon saju --birth "1990-05-15 10:30" --gender m -f text
eon western --birth "1990-05-15 10:30" --city "New York" -f text

# 两人对比
eon compat --birth "1990-05-15 10:30" --gender m \
           --partner-birth "1992-08-20 18:45" --partner-gender f -f text
```

时间按出生地当地时间填写（默认：首尔）。农历日期请加 `--lunar`。农历默认按韩国历法，
中国农历请加 `--lunar-calendar chinese`。
`--no-handbook` 会从 `analyze` 和 `prompt` 的输出中去掉解读指引，报告会短很多。

## 在 AI agent 中使用

在客户端的 MCP 配置（例如 `claude_desktop_config.json`）中加入 Eon：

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

也可以生成 prompt，通过管道交给任意 LLM 工具：

```bash
eon prompt --birth "1990-05-15 10:30" --system
```

## 文档

详细文档为英文。

| 文档 | 内容 |
|---|---|
| [CLI Reference](docs/CLI.md) | 全部命令与选项、历法与时区 |
| [MCP Server](docs/MCP.md) | 工具、参数与协议版本 |
| [Library Guide](docs/LIBRARY.md) | 架构、crate 与在 Rust 中使用 |
| [Calculation Rules](docs/CALCULATION.md) | 计算方法、依据与已知限制 |
| [Changelog](CHANGELOG.md) | 版本历史；主版本升级可能改变计算结果 |

## 参与贡献

开发流程与质量要求见 [CONTRIBUTING.md](CONTRIBUTING.md)，漏洞报告方式见 [SECURITY.md](SECURITY.md)。

## 免责声明与许可证

Eon 是研究象征性规则体系的实验性工程平台。其输出是对传统规则的确定性推算，
不构成科学、医疗、法律、心理或财务方面的建议。

本项目采用 [MIT License](LICENSE)。第三方组件及其声明（如 Apache-2.0 的 `xalen-ephem` 星历）见
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。1885–2099 年以外的冥王星数据拟合自 JPL DE441 星历
（Park et al., *The Astronomical Journal* 161:105, 2021,
[doi:10.3847/1538-3881/abd414](https://doi.org/10.3847/1538-3881/abd414)）。
