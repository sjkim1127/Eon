//! Generals, options and the fixed tables shared by the other modules.

use eon_saju::{EarthlyBranch, Element, GanZi, HeavenlyStem};
use serde::{Deserialize, Serialize};

/// Declares a field-less enum with its traditional Chinese names.
macro_rules! named_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident => $hanja:literal,)+ }) => {
        $(#[$meta])*
        #[derive(
            Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
        )]
        pub enum $name {
            $($(#[$vmeta])* $variant,)+
        }

        impl $name {
            /// Traditional Chinese name.
            pub const fn hanja(self) -> &'static str {
                match self {
                    $(Self::$variant => $hanja,)+
                }
            }
        }
    };
}
pub(crate) use named_enum;

named_enum! {
    /// The twelve generals (天將), in their order of placement.
    General {
        #[default]
        GuiRen => "貴人",
        TengShe => "螣蛇",
        ZhuQue => "朱雀",
        LiuHe => "六合",
        GouChen => "勾陳",
        QingLong => "青龍",
        TianKong => "天空",
        BaiHu => "白虎",
        TaiChang => "太常",
        XuanWu => "玄武",
        TaiYin => "太陰",
        TianHou => "天后",
    }
}

impl General {
    /// All generals, 貴人 first.
    pub const ALL: [General; 12] = [
        Self::GuiRen,
        Self::TengShe,
        Self::ZhuQue,
        Self::LiuHe,
        Self::GouChen,
        Self::QingLong,
        Self::TianKong,
        Self::BaiHu,
        Self::TaiChang,
        Self::XuanWu,
        Self::TaiYin,
        Self::TianHou,
    ];

    /// The home ganzhi of the general (《六壬大全》 卷二).
    pub const fn home(self) -> GanZi {
        use EarthlyBranch as B;
        use HeavenlyStem as S;
        match self {
            Self::GuiRen => GanZi::new(S::Ji, B::Chou),
            Self::TengShe => GanZi::new(S::Ding, B::Si),
            Self::ZhuQue => GanZi::new(S::Bing, B::Wu),
            Self::LiuHe => GanZi::new(S::Yi, B::Mao),
            Self::GouChen => GanZi::new(S::Wu, B::Chen),
            Self::QingLong => GanZi::new(S::Jia, B::Yin),
            Self::TianKong => GanZi::new(S::Wu, B::Xu),
            Self::BaiHu => GanZi::new(S::Geng, B::Shen),
            Self::TaiChang => GanZi::new(S::Ji, B::Wei),
            Self::XuanWu => GanZi::new(S::Gui, B::Hai),
            Self::TaiYin => GanZi::new(S::Xin, B::You),
            Self::TianHou => GanZi::new(S::Ren, B::Zi),
        }
    }

    /// The element of the general, that of its home branch.
    pub const fn element(self) -> Element {
        self.home().branch.element()
    }
}

named_enum! {
    /// Which table gives the day and night 貴人 of a day stem.
    NoblemanTable {
        /// 甲戊庚牛羊, the verse printed in 《六壬大全》.
        #[default]
        Standard => "甲戊庚牛羊",
        /// 甲羊戊庚牛.
        JiaYang => "甲羊戊庚牛",
    }
}

named_enum! {
    /// How the day or night 貴人 is chosen.
    NoblemanTime {
        /// Day from the 卯 hour to the 申 hour, night otherwise.
        #[default]
        ByHourBranch => "占時",
        /// Always the day 貴人.
        Day => "晝貴",
        /// Always the night 貴人.
        Night => "夜貴",
    }
}

named_enum! {
    /// How 涉害 chooses between candidates.
    SheHaiRule {
        /// Count the harm met on the way home, start and home excluded.
        #[default]
        Depth => "涉害深淺",
        /// No counting: 孟 before 仲 before 季.
        MengZhongJi => "孟仲季",
    }
}

/// School choices of a cast.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LiurenOptions {
    pub nobleman_table: NoblemanTable,
    pub nobleman_time: NoblemanTime,
    pub she_hai: SheHaiRule,
}

named_enum! {
    /// Strength of an element in the season of the month branch (旺相休囚死).
    SeasonalState {
        #[default]
        Wang => "旺",
        Xiang => "相",
        Xiu => "休",
        Qiu => "囚",
        Si => "死",
    }
}

impl SeasonalState {
    /// The state of `element` in the month of `month_branch`.
    pub const fn of(element: Element, month_branch: EarthlyBranch) -> Self {
        use eon_saju::ElementRelation as R;
        match month_branch.element().relation_to(element) {
            R::Same => Self::Wang,
            // The season generates the element.
            R::Generates => Self::Xiang,
            // The element generates the season.
            R::GeneratedBy => Self::Xiu,
            // The season controls the element.
            R::Controls => Self::Si,
            // The element controls the season.
            R::ControlledBy => Self::Qiu,
        }
    }
}

/// The traditional name of a month general (登明 for 亥, and so on).
pub const fn month_general_name(general: EarthlyBranch) -> &'static str {
    use EarthlyBranch as B;
    match general {
        B::Zi => "神后",
        B::Chou => "大吉",
        B::Yin => "功曹",
        B::Mao => "太衝",
        B::Chen => "天罡",
        B::Si => "太乙",
        B::Wu => "勝光",
        B::Wei => "小吉",
        B::Shen => "傳送",
        B::You => "從魁",
        B::Xu => "河魁",
        B::Hai => "登明",
    }
}

/// `branch` moved `steps` positions forward.
pub(crate) const fn shift(branch: EarthlyBranch, steps: i32) -> EarthlyBranch {
    EarthlyBranch::from_index(branch.index() as i32 + steps)
}

/// The branch where a day stem lodges (十干寄宮).
pub(crate) const fn lodge(stem: HeavenlyStem) -> EarthlyBranch {
    use EarthlyBranch as B;
    use HeavenlyStem as S;
    match stem {
        S::Jia => B::Yin,
        S::Yi => B::Chen,
        S::Bing | S::Wu => B::Si,
        S::Ding | S::Ji => B::Wei,
        S::Geng => B::Shen,
        S::Xin => B::Xu,
        S::Ren => B::Hai,
        S::Gui => B::Chou,
    }
}

/// The day and night 貴人 of a day stem.
pub(crate) const fn noblemen(
    stem: HeavenlyStem,
    table: NoblemanTable,
) -> (EarthlyBranch, EarthlyBranch) {
    use EarthlyBranch as B;
    use HeavenlyStem as S;
    match table {
        NoblemanTable::Standard => match stem {
            S::Jia | S::Wu | S::Geng => (B::Chou, B::Wei),
            S::Yi | S::Ji => (B::Zi, B::Shen),
            S::Bing | S::Ding => (B::Hai, B::You),
            S::Xin => (B::Wu, B::Yin),
            S::Ren | S::Gui => (B::Si, B::Mao),
        },
        NoblemanTable::JiaYang => match stem {
            S::Jia => (B::Wei, B::Chou),
            S::Yi => (B::Shen, B::Zi),
            S::Bing => (B::You, B::Hai),
            S::Ding => (B::Hai, B::You),
            S::Wu | S::Geng => (B::Chou, B::Wei),
            S::Ji => (B::Zi, B::Shen),
            S::Xin => (B::Yin, B::Wu),
            S::Ren => (B::Mao, B::Si),
            S::Gui => (B::Si, B::Mao),
        },
    }
}

/// The branch `branch` punishes (支刑); itself for 辰午酉亥.
pub(crate) const fn punishes(branch: EarthlyBranch) -> EarthlyBranch {
    use EarthlyBranch as B;
    match branch {
        B::Zi => B::Mao,
        B::Chou => B::Xu,
        B::Yin => B::Si,
        B::Mao => B::Zi,
        B::Chen => B::Chen,
        B::Si => B::Shen,
        B::Wu => B::Wu,
        B::Wei => B::Chou,
        B::Shen => B::Yin,
        B::You => B::You,
        B::Xu => B::Wei,
        B::Hai => B::Hai,
    }
}

/// The post horse (驛馬) of the trine of `branch`.
pub(crate) const fn post_horse(branch: EarthlyBranch) -> EarthlyBranch {
    use EarthlyBranch as B;
    match branch {
        B::Shen | B::Zi | B::Chen => B::Yin,
        B::Yin | B::Wu | B::Xu => B::Shen,
        B::Si | B::You | B::Chou => B::Hai,
        B::Hai | B::Mao | B::Wei => B::Si,
    }
}

/// The branch of the first day of the day's 旬.
pub(crate) const fn xun_head(day: GanZi) -> EarthlyBranch {
    EarthlyBranch::from_index(day.branch.index() as i32 - day.stem.index() as i32)
}
