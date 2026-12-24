//! The chart layer a pattern rule reads, and the predicates the rules are written in.

use crate::palace::zwds_idx_to_std_idx;
use crate::twelve_gods::BoShi;
use crate::types::{PalaceData, PalaceIndex, PatternStar, SiHuaType, ZwdsBrightness, ZwdsStar};

/// A natal or flow star as a rule sees it.
#[derive(Debug, Clone)]
pub(crate) struct ViewStar {
    /// The natal star, or the natal counterpart of a flow star.
    pub star: ZwdsStar,
    pub name_hanja: String,
    pub si_hua: Option<SiHuaType>,
    pub brightness: Option<ZwdsBrightness>,
}

#[derive(Debug, Clone)]
pub(crate) struct PatternView {
    /// 命宮 of the layer.
    pub s: PalaceIndex,
    /// 身宮 (natal view only).
    pub b: Option<PalaceIndex>,
    /// Stars by physical palace: natal stars first, then flow stars.
    pub palaces: [Vec<ViewStar>; 12],
    /// Natal 博士 ring.
    pub bo_shi: [Option<BoShi>; 12],
}

impl PatternView {
    pub fn natal(s: PalaceIndex, b: Option<PalaceIndex>, palaces: &[PalaceData; 12]) -> Self {
        Self {
            s,
            b,
            palaces: std::array::from_fn(|i| {
                palaces[i]
                    .stars
                    .iter()
                    .map(|st| ViewStar {
                        star: st.star,
                        name_hanja: st.star.hanja().to_string(),
                        si_hua: st.si_hua,
                        brightness: st.brightness,
                    })
                    .collect()
            }),
            bo_shi: std::array::from_fn(|i| palaces[i].twelve_gods.map(|g| g.bo_shi)),
        }
    }

    /// Standard branch index (子 = 0) of a palace.
    pub fn br(i: PalaceIndex) -> usize {
        zwds_idx_to_std_idx(i)
    }

    pub fn opposite(i: PalaceIndex) -> PalaceIndex {
        (i + 6) % 12
    }

    pub fn prev(i: PalaceIndex) -> PalaceIndex {
        (i + 11) % 12
    }

    pub fn next(i: PalaceIndex) -> PalaceIndex {
        (i + 1) % 12
    }

    /// 三方四正, in evidence order.
    pub fn sur(i: PalaceIndex) -> [PalaceIndex; 4] {
        [i, (i + 6) % 12, (i + 4) % 12, (i + 8) % 12]
    }

    /// Six-harmony palace (子丑, 寅亥, 卯戌, 辰酉, 巳申, 午未).
    pub fn hidden(i: PalaceIndex) -> PalaceIndex {
        // The pairs of standard branches sum to 1 (mod 12).
        let std = (13 - Self::br(i)) % 12;
        (std + 10) % 12
    }

    fn evidence(i: PalaceIndex, st: &ViewStar) -> PatternStar {
        PatternStar {
            name_hanja: st.name_hanja.clone(),
            star: Some(st.star),
            palace_idx: i,
            si_hua: st.si_hua,
        }
    }

    /// X in palace `i`.
    pub fn at(&self, i: PalaceIndex, star: ZwdsStar) -> Option<PatternStar> {
        self.palaces[i]
            .iter()
            .find(|st| st.star == star)
            .map(|st| Self::evidence(i, st))
    }

    pub fn has(&self, i: PalaceIndex, star: ZwdsStar) -> bool {
        self.palaces[i].iter().any(|st| st.star == star)
    }

    /// Every star of the set standing in palace `i`, in set order.
    pub fn any(&self, i: PalaceIndex, set: &[ZwdsStar]) -> Vec<PatternStar> {
        set.iter().filter_map(|&x| self.at(i, x)).collect()
    }

    /// X in the 三方四正 of `i`.
    pub fn insur(&self, i: PalaceIndex, star: ZwdsStar) -> Option<PatternStar> {
        Self::sur(i).into_iter().find_map(|p| self.at(p, star))
    }

    /// Every one of the stars in the 三方四正 of `i`.
    pub fn all_insur(&self, i: PalaceIndex, set: &[ZwdsStar]) -> Option<Vec<PatternStar>> {
        set.iter().map(|&x| self.insur(i, x)).collect()
    }

    /// The first star in palace `i` carrying the transformation.
    pub fn hua(&self, i: PalaceIndex, hua: SiHuaType) -> Option<PatternStar> {
        self.palaces[i]
            .iter()
            .find(|st| st.si_hua == Some(hua))
            .map(|st| Self::evidence(i, st))
    }

    /// The transformation in the 三方四正 of `i`.
    pub fn hua_insur(&self, i: PalaceIndex, hua: SiHuaType) -> Option<PatternStar> {
        Self::sur(i).into_iter().find_map(|p| self.hua(p, hua))
    }

    /// X and Y flanking palace `i`, either way round.
    pub fn jia(&self, i: PalaceIndex, x: ZwdsStar, y: ZwdsStar) -> Option<Vec<PatternStar>> {
        let (p, n) = (Self::prev(i), Self::next(i));
        match (self.at(p, x), self.at(n, y)) {
            (Some(a), Some(b)) => Some(vec![a, b]),
            _ => match (self.at(p, y), self.at(n, x)) {
                (Some(a), Some(b)) => Some(vec![a, b]),
                _ => None,
            },
        }
    }

    pub fn empty(&self, i: PalaceIndex) -> bool {
        self.palaces[i].iter().all(|st| !st.star.is_main_star())
    }

    /// X is the only major star in `i`.
    pub fn sole(&self, i: PalaceIndex, star: ZwdsStar) -> Option<PatternStar> {
        let mut majors = self.palaces[i].iter().filter(|st| st.star.is_main_star());
        match (majors.next(), majors.next()) {
            (Some(only), None) if only.star == star => Some(Self::evidence(i, only)),
            _ => None,
        }
    }

    /// Major star X in `i`, or borrowed from the opposite palace when `i` has no major star.
    pub fn maj(&self, i: PalaceIndex, star: ZwdsStar) -> Option<PatternStar> {
        self.at(i, star).or_else(|| {
            self.empty(i)
                .then(|| self.at(Self::opposite(i), star))
                .flatten()
        })
    }

    fn with_brightness(&self, i: PalaceIndex, star: ZwdsStar, levels: [ZwdsBrightness; 2]) -> bool {
        self.palaces[i]
            .iter()
            .any(|st| st.star == star && st.brightness.is_some_and(|b| levels.contains(&b)))
    }

    /// X in `i` at 廟 or 旺.
    pub fn bright(&self, i: PalaceIndex, star: ZwdsStar) -> bool {
        self.with_brightness(i, star, [ZwdsBrightness::Miao, ZwdsBrightness::Wang])
    }

    /// X in `i` at 陷 or 不.
    pub fn dim(&self, i: PalaceIndex, star: ZwdsStar) -> bool {
        self.with_brightness(i, star, [ZwdsBrightness::Xian, ZwdsBrightness::Bu])
    }

    /// A 廟/旺 star in `i` carrying the transformation.
    pub fn bright_hua(&self, i: PalaceIndex, hua: SiHuaType) -> Option<PatternStar> {
        self.palaces[i]
            .iter()
            .find(|st| {
                st.si_hua == Some(hua)
                    && matches!(
                        st.brightness,
                        Some(ZwdsBrightness::Miao | ZwdsBrightness::Wang)
                    )
            })
            .map(|st| Self::evidence(i, st))
    }

    /// The 博士 god of palace `i` when it is one of `gods`.
    pub fn bo_shi_in(&self, i: PalaceIndex, gods: &[BoShi]) -> Option<PatternStar> {
        self.bo_shi[i]
            .filter(|g| gods.contains(g))
            .map(|g| PatternStar {
                name_hanja: g.hanja().to_string(),
                star: None,
                palace_idx: i,
                si_hua: None,
            })
    }
}
