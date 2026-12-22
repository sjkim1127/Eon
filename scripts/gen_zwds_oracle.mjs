#!/usr/bin/env node
// Generate a cross-check fixture from iztro (https://github.com/SylarLong/iztro).
//
// Run outside the repository's dependency tree (do NOT add package.json to Eon):
//   NODE_PATH=/path/to/iztro/node_modules node scripts/gen_zwds_oracle.mjs \
//     > crates/eon-zwds/tests/fixtures/iztro_oracle.json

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

function hourToIztroTimeIndex(hour) {
  if (hour === 23) return 12;
  if (hour === 0) return 0;
  return Math.floor((hour + 1) / 2);
}

const out = {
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
};

console.log(JSON.stringify(out, null, 2));
