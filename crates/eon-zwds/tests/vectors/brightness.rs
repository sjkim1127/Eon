//! All 240 brightness cells (20 stars x 12 palaces), checked against `iztro` 2.7.1
//! `src/data/stars.ts` (MIT). Rows run 寅..丑; `-` marks a cell without brightness.

use eon_zwds::brightness::get_star_brightness;
use eon_zwds::types::{ZwdsBrightness, ZwdsStar};

const ROWS: [(ZwdsStar, &str); 20] = [
    (ZwdsStar::ZiWei, "旺旺得旺廟廟旺旺得旺平廟"),
    (ZwdsStar::TianJi, "得旺利平廟陷得旺利平廟陷"),
    (ZwdsStar::TaiYang, "旺廟旺旺旺得得平不陷陷不"),
    (ZwdsStar::WuQu, "得利廟平旺廟得利廟平旺廟"),
    (ZwdsStar::TianTong, "利平平廟陷不旺平平廟旺不"),
    (ZwdsStar::LianZhen, "廟平利陷平利廟平利陷平利"),
    (ZwdsStar::TianFu, "廟得廟得旺廟得旺廟得廟廟"),
    (ZwdsStar::TaiYin, "旺陷陷陷不不利旺旺廟廟廟"),
    (ZwdsStar::TanLang, "平利廟陷旺廟平利廟陷旺廟"),
    (ZwdsStar::JuMen, "廟廟陷旺旺不廟廟陷旺旺不"),
    (ZwdsStar::TianXiang, "廟陷得得廟得廟陷得得廟廟"),
    (ZwdsStar::TianLiang, "廟廟廟陷廟旺陷得廟陷廟旺"),
    (ZwdsStar::QiSha, "廟旺廟平旺廟廟旺廟平旺廟"),
    (ZwdsStar::PoJun, "得陷旺平廟旺得陷旺平廟旺"),
    (ZwdsStar::WenChang, "陷利得廟陷利得廟陷利得廟"),
    (ZwdsStar::WenQu, "平旺得廟陷旺得廟陷旺得廟"),
    (ZwdsStar::HuoXing, "廟利陷得廟利陷得廟利陷得"),
    (ZwdsStar::LingXing, "廟利陷得廟利陷得廟利陷得"),
    (ZwdsStar::QingYang, "-陷廟-陷廟-陷廟-陷廟"),
    (ZwdsStar::TuoLuo, "陷-廟陷-廟陷-廟陷-廟"),
];

fn glyph(b: Option<ZwdsBrightness>) -> char {
    match b {
        Some(ZwdsBrightness::Miao) => '廟',
        Some(ZwdsBrightness::Wang) => '旺',
        Some(ZwdsBrightness::De) => '得',
        Some(ZwdsBrightness::Li) => '利',
        Some(ZwdsBrightness::Ping) => '平',
        Some(ZwdsBrightness::Bu) => '不',
        Some(ZwdsBrightness::Xian) => '陷',
        None => '-',
    }
}

#[test]
fn all_240_brightness_cells_match_the_reference() {
    let actual = ROWS.map(|(star, _)| {
        let row: String = (0..12)
            .map(|p| glyph(get_star_brightness(star, p)))
            .collect();
        (star, row)
    });
    assert_eq!(actual, ROWS.map(|(star, row)| (star, row.to_string())));
}
