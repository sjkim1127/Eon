//! 神煞: a basic set of position facts, after 《六壬大全》 卷一 and 卷八.

use eon_saju::{EarthlyBranch, GanZi, HeavenlyStem};
use serde::{Deserialize, Serialize};

use crate::core::{lodge, named_enum, post_horse, shift, xun_head};

named_enum! {
    /// A 神煞, in report order: by day stem, day branch, month branch and the day's 旬.
    StarKind {
        #[default]
        RiDe => "日德",
        RiLu => "日祿",
        YangRen => "羊刃",
        YouDu => "游都",
        TianLuo => "天羅",
        DiWang => "地網",
        ZhiDe => "支德",
        YiMa => "驛馬",
        JieSha => "劫煞",
        HuaGai => "華蓋",
        XianChi => "咸池",
        TianDe => "天德",
        YueDe => "月德",
        TianMa => "天馬",
        TianXi => "天喜",
        YueYan => "月厭",
        DingShen => "丁神",
        XunShou => "旬首",
        XunWei => "旬尾",
        /// Listed twice, once per void branch.
        XunKong => "旬空",
    }
}

/// Where a star stands: a branch, or a stem for some 天德 and 月德.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarValue {
    Branch(EarthlyBranch),
    Stem(HeavenlyStem),
}

impl StarValue {
    pub const fn hanja(self) -> &'static str {
        match self {
            Self::Branch(b) => b.hanja(),
            Self::Stem(s) => s.hanja(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Star {
    pub kind: StarKind,
    pub value: StarValue,
}

/// 丁神: the branch that hides 丁 in the day's 旬.
pub(crate) fn ding_spirit(day: GanZi) -> EarthlyBranch {
    shift(xun_head(day), 3)
}

/// 天馬 of a month: 午申戌子寅辰, repeating from the 寅 month.
pub(crate) fn heavenly_horse(month: EarthlyBranch) -> EarthlyBranch {
    let from_yin = (i32::from(month.index()) - 2).rem_euclid(12);
    shift(EarthlyBranch::Wu, 2 * (from_yin % 6))
}

/// The stars of the day stem: 日德, 日祿, 羊刃, 游都.
fn stem_stars(stem: HeavenlyStem) -> [EarthlyBranch; 4] {
    use EarthlyBranch::{Chen, Chou, Hai, Mao, Shen, Si, Wei, Wu, Xu, Yin, You, Zi};
    use HeavenlyStem as S;
    match stem {
        S::Jia => [Yin, Yin, Mao, Chou],
        S::Yi => [Shen, Mao, Chen, Zi],
        S::Bing => [Si, Si, Wu, Yin],
        S::Ding => [Hai, Wu, Wei, Si],
        S::Wu => [Si, Si, Wu, Shen],
        S::Ji => [Yin, Wu, Wei, Chou],
        S::Geng => [Shen, Shen, You, Zi],
        S::Xin => [Si, You, Xu, Yin],
        S::Ren => [Hai, Hai, Zi, Si],
        S::Gui => [Si, Zi, Chou, Shen],
    }
}

/// 劫煞, 華蓋 and 咸池 of the trine of the day branch.
fn trine_stars(branch: EarthlyBranch) -> [EarthlyBranch; 3] {
    use EarthlyBranch::{Chen, Chou, Hai, Mao, Shen, Si, Wei, Wu, Xu, Yin, You, Zi};
    match branch {
        Shen | Zi | Chen => [Si, Chen, You],
        Yin | Wu | Xu => [Hai, Xu, Mao],
        Si | You | Chou => [Yin, Chou, Wu],
        Hai | Mao | Wei => [Shen, Wei, Zi],
    }
}

/// 天德, 月德, 天喜 and 月厭 of the month branch.
fn month_stars(month: EarthlyBranch) -> (StarValue, HeavenlyStem, EarthlyBranch, EarthlyBranch) {
    use EarthlyBranch as B;
    use HeavenlyStem as S;
    let stem = StarValue::Stem;
    let branch = StarValue::Branch;
    let (tian_de, yue_de, tian_xi) = match month {
        B::Yin => (stem(S::Ding), S::Bing, B::Xu),
        B::Mao => (branch(B::Shen), S::Jia, B::Xu),
        B::Chen => (stem(S::Ren), S::Ren, B::Xu),
        B::Si => (stem(S::Xin), S::Geng, B::Chou),
        B::Wu => (branch(B::Hai), S::Bing, B::Chou),
        B::Wei => (stem(S::Jia), S::Jia, B::Chou),
        B::Shen => (stem(S::Gui), S::Ren, B::Chen),
        B::You => (branch(B::Yin), S::Geng, B::Chen),
        B::Xu => (stem(S::Bing), S::Bing, B::Chen),
        B::Hai => (stem(S::Yi), S::Jia, B::Wei),
        B::Zi => (branch(B::Si), S::Ren, B::Wei),
        B::Chou => (stem(S::Geng), S::Geng, B::Wei),
    };
    // 月厭 starts at 戌 in the 寅 month and runs backwards.
    let yue_yan = shift(B::Zi, -i32::from(month.index()));
    (tian_de, yue_de, tian_xi, yue_yan)
}

pub(crate) fn stars(day: GanZi, month: EarthlyBranch) -> Vec<Star> {
    use StarKind::*;
    let [de, lu, ren, du] = stem_stars(day.stem);
    let net = shift(lodge(day.stem), 1);
    let [jie, gai, chi] = trine_stars(day.branch);
    let (tian_de, yue_de, tian_xi, yue_yan) = month_stars(month);
    let head = xun_head(day);

    let branches = |list: &[(StarKind, EarthlyBranch)]| -> Vec<Star> {
        list.iter()
            .map(|&(kind, b)| Star {
                kind,
                value: StarValue::Branch(b),
            })
            .collect()
    };
    let mut out = branches(&[
        (RiDe, de),
        (RiLu, lu),
        (YangRen, ren),
        (YouDu, du),
        (TianLuo, net),
        (DiWang, shift(net, 6)),
        (ZhiDe, shift(day.branch, 5)),
        (YiMa, post_horse(day.branch)),
        (JieSha, jie),
        (HuaGai, gai),
        (XianChi, chi),
    ]);
    out.push(Star {
        kind: TianDe,
        value: tian_de,
    });
    out.push(Star {
        kind: YueDe,
        value: StarValue::Stem(yue_de),
    });
    out.extend(branches(&[
        (TianMa, heavenly_horse(month)),
        (TianXi, tian_xi),
        (YueYan, yue_yan),
        (DingShen, ding_spirit(day)),
        (XunShou, head),
        (XunWei, shift(head, 9)),
        (XunKong, shift(head, 10)),
        (XunKong, shift(head, 11)),
    ]));
    out
}
