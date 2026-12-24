use crate::support::hex;
use eon_iching::{legge, zhouyi};

#[test]
fn quoted_passages() {
    let qian = zhouyi(hex(1));
    assert_eq!(qian.judgment, "元亨。利貞。");
    assert_eq!(qian.lines[0], "初九：潛龍勿用。");
    assert_eq!(qian.use_line.as_deref(), Some("用九：見羣龍无首，吉。"));
    let ge = zhouyi(hex(49));
    assert_eq!(ge.judgment, "已日乃孚，元亨。利貞。悔亡。");
    assert_eq!(ge.great_image, "澤中有火，革；君子以治歷明時。");
    assert_eq!(zhouyi(hex(2)).use_line.as_deref(), Some("用六：利永貞。"));
    assert_eq!(
        legge(hex(1)).judgment,
        "Khien (represents) what is great and originating, penetrating, advantageous, correct and firm."
    );
    assert_eq!(
        legge(hex(49)).great_image,
        "(The trigram representing the waters of) a marsh and that for fire in the midst of them \
         form Ko. The superior man, in accordance with this, regulates his (astronomical) \
         calculations, and makes clear the seasons and times."
    );
}

#[test]
fn every_record_matches_its_hexagram() {
    let positions = ["初", "二", "三", "四", "五", "上"];
    for kw in 1..=64 {
        let h = hex(kw);
        let (zh, en) = (zhouyi(h), legge(h));
        assert_eq!((zh.number, en.number), (kw, kw));
        assert_eq!(zh.name, h.name());
        let bits: String = (1..=6)
            .map(|p| if h.is_yang(p) { '1' } else { '0' })
            .collect();
        assert_eq!(zh.bits, bits, "{kw}");
        assert_eq!(zh.use_line.is_some(), kw <= 2);
        assert_eq!(zh.use_line_image.is_some(), kw <= 2);
        assert_eq!(en.use_line.is_some(), kw <= 2);
        assert_eq!(en.use_line_image.is_some(), kw <= 2);
        assert!(!zh.tuan.is_empty() && !en.tuan.is_empty());
        for (i, line) in zh.lines.iter().enumerate() {
            let digit = if h.is_yang(i as u8 + 1) { "九" } else { "六" };
            // 初九, 九二, ..., 上六
            let label = if i == 0 || i == 5 {
                format!("{}{digit}：", positions[i])
            } else {
                format!("{digit}{}：", positions[i])
            };
            assert!(line.starts_with(&label), "{kw}: {line}");
        }
        for i in 0..6 {
            assert!(!zh.line_images[i].is_empty());
            assert!(!en.lines[i].is_empty() && !en.line_images[i].is_empty());
        }
    }
}
