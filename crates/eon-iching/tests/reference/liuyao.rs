use crate::support::{calendar, hex};
use eon_iching::{
    build_chart, Cast, ChangeTag, ClashBasis, ClashEffect, LiuYaoChart, Role, YaoLine,
};

const CHARTS: &str = include_str!("vectors/charts.csv");

struct Vector {
    id: String,
    header: [String; 4],
    result: String,
    rows: Vec<Vec<String>>,
    hidden: String,
}

fn vectors() -> Vec<Vector> {
    let mut out: Vec<Vector> = Vec::new();
    for line in CHARTS.lines() {
        if let Some(rest) = line.strip_prefix("# V-") {
            let mut parts = rest.split_whitespace();
            let id = parts.next().expect("id").to_string();
            let mut field = |key: &str| {
                parts
                    .next()
                    .and_then(|p| p.strip_prefix(key))
                    .expect("field")
                    .to_string()
            };
            let header = [
                field("values="),
                field("month="),
                field("day="),
                field("void="),
            ];
            out.push(Vector {
                id,
                header,
                result: String::new(),
                rows: Vec::new(),
                hidden: String::new(),
            });
        } else if let Some(hidden) = line.strip_prefix("# hidden: ") {
            out.last_mut().expect("vector").hidden = hidden.to_string();
        } else if let Some(result) = line.strip_prefix("# ") {
            out.last_mut().expect("vector").result = result.to_string();
        } else if !line.starts_with("pos,") {
            let row = line.split(',').map(str::to_string).collect();
            out.last_mut().expect("vector").rows.push(row);
        }
    }
    out
}

fn chart_of(values: &str, month: &str, day: &str) -> LiuYaoChart {
    build_chart(
        &Cast::parse_lines(values).expect("values"),
        calendar(month, day),
    )
}

fn flags(line: &YaoLine) -> Vec<&'static str> {
    [
        (line.void, "void"),
        (line.month_break, "month_break"),
        (line.on_month, "on_month"),
        (line.on_day, "on_day"),
        (line.residual_qi, "residual_qi"),
        (line.day_clash, "day_clash"),
    ]
    .into_iter()
    .filter_map(|(set, name)| set.then_some(name))
    .collect()
}

fn effect(effect: &Option<ClashEffect>) -> String {
    match effect {
        None => String::new(),
        Some(ClashEffect::DayBreak) => "day_break".to_string(),
        Some(ClashEffect::HiddenMovement { basis }) => {
            let basis: Vec<String> = basis
                .iter()
                .map(|b| match b {
                    ClashBasis::MonthState => "month_state".to_string(),
                    ClashBasis::ResidualQi => "residual_qi".to_string(),
                    ClashBasis::DaySameElement => "day_same_element".to_string(),
                    ClashBasis::MovingSupport { line } => format!("moving_support:{line}"),
                })
                .collect();
            format!("hidden_moving({})", basis.join("|"))
        }
    }
}

fn changed(line: &YaoLine) -> String {
    let Some(c) = &line.changed else {
        return String::new();
    };
    let mut parts = vec![c.najia.hanja(), c.relative.hanja().to_string()];
    for tag in &c.tags {
        parts.push(
            match tag {
                ChangeTag::Advance => "advance",
                ChangeTag::Retreat => "retreat",
                ChangeTag::ReturnGenerate => "return_generate",
                ChangeTag::ReturnControl => "return_control",
            }
            .to_string(),
        );
    }
    if c.void {
        parts.push("changed_void".to_string());
    }
    if c.month_break {
        parts.push("changed_month_break".to_string());
    }
    parts.join(" ")
}

fn row(line: &YaoLine) -> Vec<String> {
    vec![
        line.position.to_string(),
        line.value.value().to_string(),
        line.spirit.hanja().to_string(),
        line.najia.hanja(),
        line.element.hanja().to_string(),
        line.relative.hanja().to_string(),
        match line.role {
            Some(Role::Subject) => "世",
            Some(Role::Object) => "應",
            None => "",
        }
        .to_string(),
        line.season.hanja().to_string(),
        flags(line).join(" "),
        effect(&line.clash_effect),
        changed(line),
    ]
}

fn hidden_text(chart: &LiuYaoChart) -> Vec<String> {
    chart
        .hidden
        .iter()
        .map(|h| {
            format!(
                "line {} {} {}{} under {}",
                h.position,
                h.relative.hanja(),
                h.najia.hanja(),
                h.element.hanja(),
                h.flying.hanja()
            )
        })
        .collect()
}

#[test]
fn classical_charts() {
    let all = vectors();
    assert_eq!(all.len(), 13);
    assert_eq!(all.iter().map(|v| v.rows.len()).sum::<usize>(), 78);
    for v in all {
        let [values, month, day, void] = &v.header;
        let chart = chart_of(values, month, day);
        let id = &v.id;
        let voids: String = chart.void_branches.iter().map(|b| b.hanja()).collect();
        assert_eq!(&voids, void, "{id}");

        let name = |h: eon_iching::Hexagram| format!("{} {}", h.king_wen(), h.name());
        let head = format!(
            "{} {}{} {} shi={} ying={}",
            name(chart.primary),
            chart.palace.name(),
            chart.palace.element().hanja(),
            chart.generation.hanja(),
            chart.shi,
            chart.ying
        );
        let moving: Vec<String> = chart
            .lines
            .iter()
            .filter(|l| l.changed.is_some())
            .map(|l| l.position.to_string())
            .collect();
        let tail = match chart.changed {
            None => ", static".to_string(),
            Some(c) => format!(" -> {}, moving {}", name(c), moving.join(",")),
        };
        assert_eq!(format!("{head}{tail}"), v.result, "{id}");

        for (line, expected) in chart.lines.iter().zip(&v.rows) {
            assert_eq!(&row(line), expected, "{id} line {}", line.position);
        }

        let expected: Vec<&str> = match v.hidden.as_str() {
            "none" => Vec::new(),
            text => text.split("; ").collect(),
        };
        let void_hidden: Vec<bool> = expected.iter().map(|e| e.ends_with(" (void)")).collect();
        let expected: Vec<&str> = expected
            .iter()
            .map(|e| e.trim_end_matches(" (void)"))
            .collect();
        assert_eq!(hidden_text(&chart), expected, "{id}");
        for (hidden, void) in chart.hidden.iter().zip(void_hidden) {
            assert!(!void || hidden.void, "{id}");
        }
    }
}

#[test]
fn day_clash_branches_on_gou() {
    let line = |month: &str, day: &str, position: usize| {
        chart_of("877777", month, day).lines[position - 1].clone()
    };
    let chart = chart_of("877777", "午", "丙辰");
    assert_eq!(chart.primary, hex(44));
    assert_eq!((chart.shi, chart.ying), (1, 4));
    assert_eq!(hidden_text(&chart), ["line 2 妻財 甲寅木 under 辛亥"]);

    // F
    let f = line("午", "丙辰", 6);
    assert_eq!(
        effect(&f.clash_effect),
        "hidden_moving(month_state|day_same_element)"
    );
    // H: the month break wins.
    let h = line("辰", "戊辰", 6);
    assert_eq!(flags(&h), ["void", "month_break", "day_clash"]);
    assert_eq!(effect(&h.clash_effect), "day_break");
    // J
    let j = line("辰", "癸巳", 2);
    assert!(j.day_clash);
    assert_eq!(effect(&j.clash_effect), "day_break");
    assert!(line("辰", "癸巳", 6).month_break);
    assert!(line("辰", "癸巳", 4).void);
    // G
    let g = line("寅", "甲辰", 6);
    assert_eq!(g.season.hanja(), "死");
    assert_eq!(effect(&g.clash_effect), "hidden_moving(day_same_element)");
    assert!(line("寅", "甲辰", 5).month_break);
}

#[test]
fn a_month_broken_line_with_moving_support_is_a_day_break() {
    // 乾: line 2 甲寅 木, supported by a moving line 1 甲子 水, broken in 申月, clashed by 申 day.
    let chart = chart_of("977777", "申", "甲申");
    let line = &chart.lines[1];
    assert_eq!(line.najia.hanja(), "甲寅");
    assert!(line.month_break && line.day_clash);
    assert_eq!(effect(&line.clash_effect), "day_break");
    // The same support without the month break is a hidden movement.
    let chart = chart_of("977777", "辰", "戊申");
    assert_eq!(
        effect(&chart.lines[1].clash_effect),
        "hidden_moving(residual_qi|moving_support:1)"
    );
}

#[test]
fn a_moving_line_has_no_clash_effect() {
    let chart = chart_of("797777", "辰", "戊申");
    let line = &chart.lines[1];
    assert!(line.day_clash && line.changed.is_some());
    assert_eq!(line.clash_effect, None);
}

#[test]
fn every_advance_and_retreat_occurrence() {
    let expected = [
        "2,震,兌,庚寅,丁卯,advance",
        "3,兌,乾,丁丑,甲辰,advance",
        "5,震,兌,庚申,丁酉,advance",
        "6,兌,乾,丁未,壬戌,advance",
        "2,兌,震,丁卯,庚寅,retreat",
        "3,乾,兌,甲辰,丁丑,retreat",
        "5,兌,震,丁酉,庚申,retreat",
        "6,乾,兌,壬戌,丁未,retreat",
        "1,坎,離,戊寅,己卯,advance",
        "2,離,坎,己丑,戊辰,advance",
        "4,坎,離,戊申,己酉,advance",
        "5,離,坎,己未,戊戌,advance",
        "1,離,坎,己卯,戊寅,retreat",
        "2,坎,離,戊辰,己丑,retreat",
        "4,離,坎,己酉,戊申,retreat",
        "5,坎,離,戊戌,己未,retreat",
    ];
    let mut found = std::collections::BTreeSet::new();
    for primary in 0..64u32 {
        for moving in 1..64u32 {
            let values: String = (0..6)
                .map(|i| match (primary >> i & 1, moving >> i & 1) {
                    (1, 0) => '7',
                    (1, _) => '9',
                    (_, 0) => '8',
                    _ => '6',
                })
                .collect();
            let chart = chart_of(&values, "子", "甲子");
            let changed_hex = chart.changed.expect("moving");
            for line in &chart.lines {
                let Some(c) = &line.changed else { continue };
                for tag in &c.tags {
                    let kind = match tag {
                        ChangeTag::Advance => "advance",
                        ChangeTag::Retreat => "retreat",
                        _ => continue,
                    };
                    let p = line.position;
                    let trigram = |h: eon_iching::Hexagram| {
                        if p <= 3 {
                            h.lower().name()
                        } else {
                            h.upper().name()
                        }
                    };
                    found.insert(format!(
                        "{p},{},{},{},{},{kind}",
                        trigram(chart.primary),
                        trigram(changed_hex),
                        line.najia.hanja(),
                        c.najia.hanja()
                    ));
                }
            }
        }
    }
    let expected: std::collections::BTreeSet<String> =
        expected.iter().map(|s| s.to_string()).collect();
    assert_eq!(found, expected);
}
