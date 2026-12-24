# Zi Wei Dou Shu test vectors

Expected values produced outside this repository by running MIT-licensed packages; none of them is
Eon output.
The generators use the Chinese lunar calendar, so the tests that read these files select it.

| File | Generator |
|---|---|
| `natal_stars.jsonl`, `horoscope.jsonl`, `leap_and_late_zi.txt`, `tong_xian.txt` | `iztro` 2.7.1 (`x-iztro` 0.10.0 agrees on the natal stars and layers) |
| `zhongzhou_sihua.jsonl` | `fortel-ziweidoushu` 1.3.4 (`standard` column: `iztro` 2.7.1) |
| `patterns_positive.txt`, `patterns_complete.txt`, `patterns_limit.jsonl` | `x-iztro` 0.10.0 |
| `patterns_eon_only.txt`, `patterns_union.txt` | Eon's written rules applied to `x-iztro` 0.10.0 star positions |

The pattern files stay as generated. Hits Eon drops on purpose, to follow 《紫微斗數全書》, are
listed in `patterns.rs` (`BOOK_DEPARTURES` and the 祿衰馬困 filter).

- iztro: Copyright (c) Sylar Long, MIT, https://github.com/SylarLong/iztro
- x-iztro: Copyright (c) 2026 x-haose, MIT, https://github.com/x-haose/x-iztro
- fortel-ziweidoushu: Copyright (c) 2022 Airic Yu, MIT, https://github.com/airicyu/fortel-ziweidoushu
