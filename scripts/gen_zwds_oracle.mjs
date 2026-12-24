#!/usr/bin/env node
// Generate a cross-check fixture from iztro (https://github.com/SylarLong/iztro).
//
// Run outside the repository's dependency tree (do NOT add package.json to Eon):
//   NODE_PATH=/path/to/iztro/node_modules node scripts/gen_zwds_oracle.mjs \
//     > crates/eon-zwds/tests/fixtures/iztro_oracle.json
//   NODE_PATH=/path/to/iztro/node_modules node scripts/gen_zwds_oracle.mjs --full \
//     > crates/eon-zwds/tests/fixtures/iztro_full_oracle.json
//
// `--full [count] [seed]` writes the whole-chart fixture: every star with its brightness and
// 四化, the four twelve-god groups, 大限, 小限 and the limit layers with their flow stars, for
// `count` pseudo-random births (default 240). A larger sweep can be checked without committing it:
//   ... gen_zwds_oracle.mjs --full 20000 7 > /tmp/sweep.json
//   EON_ZWDS_ORACLE=/tmp/sweep.json cargo test -p eon-zwds --test iztro_oracle

import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const { astro } = require("iztro");
const iztroPkg = require("iztro/package.json");

const cases = [
  // Standard reference charts across bureaus, genders, and decades
  { id: "ref-2004-11-27-m-hai", year: 2004, month: 11, day: 27, hour: 22, isMale: true, fixLeap: false },
  { id: "ref-1990-05-15-m-si", year: 1990, month: 5, day: 15, hour: 10, isMale: true, fixLeap: false },
  { id: "ref-1990-05-15-f-si", year: 1990, month: 5, day: 15, hour: 10, isMale: false, fixLeap: false },
  { id: "ref-1985-02-01-f-zi", year: 1985, month: 2, day: 1, hour: 0, isMale: false, fixLeap: false },
  { id: "ref-1978-08-19-m-wu", year: 1978, month: 8, day: 19, hour: 12, isMale: true, fixLeap: false },
  { id: "ref-1965-12-30-f-you", year: 1965, month: 12, day: 30, hour: 18, isMale: false, fixLeap: false },
  { id: "ref-2000-01-01-m-yin", year: 2000, month: 1, day: 1, hour: 4, isMale: true, fixLeap: false },
  { id: "ref-2013-07-15-f-shen", year: 2013, month: 7, day: 15, hour: 16, isMale: false, fixLeap: false },
  { id: "ref-2012-06-21-f-shen-kst-cst", year: 2012, month: 6, day: 21, hour: 16, isMale: false, fixLeap: false, note: "New Moon 2012-06-19 15:02 UTC = 23:02 CST (5-01 on Jun 19) vs 00:02 KST (5-01 on Jun 20)" },
  { id: "ref-2020-03-08-m-mao", year: 2020, month: 3, day: 8, hour: 6, isMale: true, fixLeap: false },
  { id: "ref-2024-09-17-f-xu", year: 2024, month: 9, day: 17, hour: 20, isMale: false, fixLeap: false },
  // Leap 2nd month in 2023: day 15 (keeps month 2) vs day 16 (SplitAtDay15 advances to month 3)
  { id: "leap-2023-04-05-keep", year: 2023, month: 4, day: 5, hour: 12, isMale: true, fixLeap: false },
  { id: "leap-2023-04-06-keep", year: 2023, month: 4, day: 6, hour: 12, isMale: true, fixLeap: false },
  { id: "leap-2023-04-06-split", year: 2023, month: 4, day: 6, hour: 12, isMale: true, fixLeap: true },
  // Late-Zi (23:00-23:59): iztro timeIndex 12 shifts to next solar day
  { id: "late-zi-2024-05-10-f", year: 2024, month: 5, day: 10, hour: 23, isMale: false, fixLeap: false },
];

function full(count, seed) {
  const { solar2lunar } = require("lunar-lite");
  // mulberry32: the same seed always gives the same cases.
  let state = seed >>> 0;
  const rand = (n) => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return Math.floor((((t ^ (t >>> 14)) >>> 0) / 4294967296) * n);
  };
  const iso = (ms) => new Date(ms).toISOString().slice(0, 10);
  const DAY = 86400000;
  const FIRST = Date.UTC(1900, 1, 1);
  const LAST = Date.UTC(2099, 11, 1);
  const leapDays = [];
  for (let ms = FIRST; ms < LAST - 90 * 365 * DAY + 100 * 365 * DAY; ms += DAY) {
    if (ms >= LAST) break;
    if (solar2lunar(iso(ms)).isLeap) leapDays.push(ms);
  }

  const lines = [];
  for (let i = 0; i < count; i++) {
    const birth = i % 4 === 1 ? leapDays[rand(leapDays.length)] : FIRST + rand((LAST - FIRST) / DAY - 400) * DAY;
    const hour = i % 4 === 2 ? 23 : rand(24);
    const c = {
      date: iso(birth),
      hour,
      male: rand(2) === 0,
      fixLeap: rand(2) === 0,
      zhongzhou: i % 5 === 3,
      // Late 子 (23:00) counted as the next day.
      nextDay: rand(2) === 0,
    };
    const chart = astro.withOptions({
      type: "solar",
      dateStr: c.date,
      timeIndex: hourToIztroTimeIndex(c.hour),
      gender: c.male ? "男" : "女",
      fixLeap: c.fixLeap,
      language: "zh-TW",
      config: {
        algorithm: c.zhongzhou ? "zhongzhou" : "default",
        dayDivide: c.nextDay ? "forward" : "current",
      },
    });
    const raw = chart.rawDates.lunarDate;
    const limits = [];
    for (let k = 0; k < 3; k++) {
      // The first target is inside the childhood limit more often than not.
      const span = k === 0 ? 7 * 365 : 100 * 365;
      const target = Math.min(birth + (400 + rand(span)) * DAY, LAST);
      limits.push(horoscope(chart, iso(target), rand(4) === 0 ? 23 : rand(24)));
    }
    lines.push(
      JSON.stringify({
        ...c,
        lunar: [raw.lunarYear, raw.lunarMonth, raw.lunarDay, raw.isLeap],
        soul: chart.earthlyBranchOfSoulPalace,
        body: chart.earthlyBranchOfBodyPalace,
        bureau: chart.fiveElementsClass,
        masters: `${chart.soul} ${chart.body}`,
        palaces: chart.palaces.map((p) => ({
          head: `${p.heavenlyStem}${p.earthlyBranch} ${p.name}`,
          stars: [...p.majorStars, ...p.minorStars, ...p.adjectiveStars]
            .map((s) => `${s.name}:${s.brightness ?? ""}:${s.mutagen ?? ""}`)
            .sort()
            .join(" "),
          gods: `${p.changsheng12} ${p.boshi12} ${p.jiangqian12} ${p.suiqian12}`,
          decadal: `${p.decadal.range.join("-")} ${p.decadal.heavenlyStem}${p.decadal.earthlyBranch}`,
          ages: p.ages.slice(0, 3).join(","),
        })),
        limits,
      }),
    );
  }
  console.log(
    `{"generator":"scripts/gen_zwds_oracle.mjs --full ${count} ${seed}",` +
      `"iztroVersion":"${iztroPkg.version}","cases":[\n${lines.join(",\n")}\n]}`,
  );
}

function horoscope(chart, date, hour) {
  const h = chart.horoscope(date, hourToIztroTimeIndex(hour));
  const layer = (l) => {
    // The layer's palace names always count from its 命宮.
    if (l.palaceNames[l.index] !== "命宮") throw new Error(`palace names of ${date}`);
    return {
      head: `${l.index} ${l.heavenlyStem}${l.earthlyBranch} ${l.mutagen.join(" ")}`,
      stars: (l.stars ?? [])
        .flatMap((stars, p) => stars.map((s) => `${s.name}@${p}`))
        .sort()
        .join(" "),
    };
  };
  const gods = h.yearly.yearlyDecStar;
  return {
    date,
    hour,
    age: h.age.nominalAge,
    childhood: h.decadal.name === "童限",
    decadal: layer(h.decadal),
    minor: layer(h.age),
    annual: layer(h.yearly),
    monthly: layer(h.monthly),
    daily: layer(h.daily),
    hourly: layer(h.hourly),
    annualGods: gods.suiqian12.map((s, p) => `${s}/${gods.jiangqian12[p]}`).join(" "),
  };
}

function hourToIztroTimeIndex(hour) {
  if (hour === 23) return 12;
  if (hour === 0) return 0;
  return Math.floor((hour + 1) / 2);
}

const basic = () => ({
  generator: "scripts/gen_zwds_oracle.mjs",
  iztroVersion: iztroPkg.version,
  cases: cases.map((c) => {
    const dateStr = `${c.year}-${String(c.month).padStart(2, "0")}-${String(c.day).padStart(2, "0")}`;
    const timeIdx = hourToIztroTimeIndex(c.hour);
    const gender = c.isMale ? "男" : "女";
    const chart = astro.bySolar(dateStr, timeIdx, gender, c.fixLeap, "zh-TW");
    const majorPositions = {};
    for (const p of chart.palaces) {
      for (const s of p.majorStars) {
        majorPositions[s.name] = p.earthlyBranch;
      }
    }
    return {
      ...c,
      lunarDate: chart.lunarDate,
      rawLunarDate: chart.rawDates.lunarDate,
      soulBranch: chart.earthlyBranchOfSoulPalace,
      bodyBranch: chart.earthlyBranchOfBodyPalace,
      fiveElementsClass: chart.fiveElementsClass,
      soulMaster: chart.soul,
      bodyMaster: chart.body,
      palaces: chart.palaces.map((p) => ({
        name: p.name,
        stem: p.heavenlyStem,
        branch: p.earthlyBranch,
        majorStars: p.majorStars.map((s) => s.name),
      })),
      majorPositions,
    };
  }),
});

// No process.exit: it would cut off output still being written to a pipe.
if (process.argv[2] === "--full") {
  full(Number(process.argv[3] ?? 240), Number(process.argv[4] ?? 1));
} else {
  console.log(JSON.stringify(basic(), null, 2));
}
