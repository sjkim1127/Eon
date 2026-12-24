//! The 74 pattern conditions. `s` is the 命宮 of the view.

use super::info::PATTERNS;
use super::view::PatternView;
use crate::twelve_gods::BoShi;
use crate::types::PatternKey as K;
use crate::types::SiHuaType::{HuaJi, HuaKe, HuaLu, HuaQuan};
use crate::types::ZwdsStar::{self, *};
use crate::types::{DestinyPattern, PalaceIndex, PatternStar, SiHuaType};

use PatternView as V;

/// Standard branch indices.
const ZI: usize = 0;
const CHOU: usize = 1;
const YIN: usize = 2;
const MAO: usize = 3;
const CHEN: usize = 4;
const SI: usize = 5;
const WU: usize = 6;
const WEI: usize = 7;
const SHEN: usize = 8;
const YOU: usize = 9;
const XU: usize = 10;
const HAI: usize = 11;

const SHA6: [ZwdsStar; 6] = [HuoXing, LingXing, QingYang, TuoLuo, DiKong, DiJie];
const JI6: [ZwdsStar; 6] = [ZuoFu, YouBi, WenChang, WenQu, TianKui, TianYue];
const KW: [ZwdsStar; 4] = [XunKong, KongWang, JieLu, JieKong];
const VOID: [ZwdsStar; 4] = [TianKong, DiKong, JieKong, XunKong];
const SPL: [ZwdsStar; 3] = [QiSha, PoJun, TanLang];
const JYTL: [ZwdsStar; 4] = [TianJi, TaiYin, TianTong, TianLiang];
const ZFLWX: [ZwdsStar; 5] = [ZiWei, TianFu, LianZhen, WuQu, TianXiang];

/// Which view is being read; the two limit-only rules depend on it.
#[derive(Clone, Copy)]
enum Extra<'a> {
    Plain,
    Decadal { yearly: &'a V, minor: PalaceIndex },
}

pub(super) fn evaluate(view: &V) -> Vec<DestinyPattern> {
    run(view, Extra::Plain, false)
}

pub(super) fn evaluate_yearly(view: &V) -> Vec<DestinyPattern> {
    run(view, Extra::Plain, true)
}

pub(super) fn evaluate_decadal(view: &V, yearly: &V, minor: PalaceIndex) -> Vec<DestinyPattern> {
    run(view, Extra::Decadal { yearly, minor }, true)
}

/// Collects the hits of one view in table order.
struct Hits(Vec<DestinyPattern>);

impl Hits {
    fn push(
        &mut self,
        key: K,
        palace: PalaceIndex,
        variant: Option<&str>,
        broken: bool,
        stars: Vec<PatternStar>,
    ) {
        let variant = variant.map(str::to_string);
        let seen = self
            .0
            .iter()
            .any(|p| p.key == Some(key) && p.palace_idx == Some(palace) && p.variant == variant);
        if seen {
            return;
        }
        let Some(info) = PATTERNS.iter().find(|i| i.key == key) else {
            return;
        };
        self.0.push(DestinyPattern {
            name_hanja: info.hanja.to_string(),
            name_korean: info.english.to_string(),
            name_english: info.english.to_string(),
            is_auspicious: info.is_auspicious,
            description_korean: info.description.to_string(),
            description_english: info.description.to_string(),
            key: Some(key),
            palace_idx: Some(palace),
            variant,
            broken,
            stars,
        });
    }

    /// A plain hit: no variant, not broken.
    fn hit(&mut self, key: K, palace: PalaceIndex, stars: Option<Vec<PatternStar>>) {
        if let Some(stars) = stars {
            self.push(key, palace, None, false, stars);
        }
    }

    fn variant(
        &mut self,
        key: K,
        palace: PalaceIndex,
        variant: &str,
        stars: Option<Vec<PatternStar>>,
    ) {
        if let Some(stars) = stars {
            self.push(key, palace, Some(variant), false, stars);
        }
    }
}

/// Both pieces of evidence, or nothing.
fn pair(a: Option<PatternStar>, b: Option<PatternStar>) -> Option<Vec<PatternStar>> {
    Some(vec![a?, b?])
}

fn join(mut a: Vec<PatternStar>, b: impl IntoIterator<Item = PatternStar>) -> Vec<PatternStar> {
    a.extend(b);
    a
}

/// `Some(list)` when the list is not empty.
fn some(list: Vec<PatternStar>) -> Option<Vec<PatternStar>> {
    (!list.is_empty()).then_some(list)
}

/// No SHA6 star and no 化忌 anywhere in the 三方四正 of `i`.
fn nosha(v: &V, i: PalaceIndex) -> bool {
    V::sur(i)
        .into_iter()
        .all(|p| v.any(p, &SHA6).is_empty() && v.hua(p, HuaJi).is_none())
}

/// The first supporting star or auspicious transformation in `i`.
fn auspicious(v: &V, i: PalaceIndex) -> Option<PatternStar> {
    JI6.into_iter().find_map(|x| v.at(i, x)).or_else(|| {
        [HuaLu, HuaQuan, HuaKe]
            .into_iter()
            .find_map(|h| v.hua(i, h))
    })
}

/// `jun_chen_qing_hui`, four independent variants.
fn jun_chen(v: &V, hits: &mut Hits) {
    let (s, o) = (v.s, V::opposite(v.s));
    let key = K::JunChenQingHui;
    let clean = nosha(v, s);
    if clean {
        if let (Some(zw), Some(pj), Some(zy)) =
            (v.at(s, ZiWei), v.at(s, PoJun), v.jia(s, ZuoFu, YouBi))
        {
            hits.variant(key, s, "zi_po_zuo_you_jia", Some(join(vec![zw, pj], zy)));
        }
        if let (Some(zw), Some(tx)) = (v.at(s, ZiWei), v.at(s, TianXiang)) {
            let axis = pair(v.at(s, WenChang), v.at(o, WenQu))
                .or_else(|| pair(v.at(s, WenQu), v.at(o, WenChang)));
            if let Some(axis) = axis {
                hits.variant(
                    key,
                    s,
                    "zi_xiang_chang_qu_axis",
                    Some(join(vec![zw, tx], axis)),
                );
            }
        }
        if let Some(tf) = v.at(s, TianFu) {
            let flank: Option<Vec<_>> = JYTL
                .into_iter()
                .map(|x| v.maj(V::prev(s), x).or_else(|| v.maj(V::next(s), x)))
                .collect();
            if let Some(flank) = flank {
                hits.variant(
                    key,
                    s,
                    "tian_fu_ji_yin_tong_liang_jia",
                    Some(join(vec![tf], flank)),
                );
            }
        }
    }
    if let (Some(zw), Some(zf), Some(yb)) = (v.at(s, ZiWei), v.at(s, ZuoFu), v.at(s, YouBi)) {
        hits.push(
            key,
            s,
            Some("zi_zuo_you_tong_gong"),
            !clean,
            vec![zw, zf, yb],
        );
    }
}

/// `lu_shuai_ma_kun` (limit views).
fn lu_shuai_ma_kun(v: &V, hits: &mut Hits) {
    let s = v.s;
    let decayed = V::sur(s).into_iter().find_map(|p| {
        let lu = v.at(p, LuCun)?;
        let decay = VOID
            .into_iter()
            .chain([DaHao, DiJie])
            .find_map(|x| v.at(p, x))
            .or_else(|| v.bo_shi_in(p, &[BoShi::DaHao, BoShi::XiaoHao]))?;
        Some([lu, decay])
    });
    let trapped = V::sur(s).into_iter().find_map(|q| {
        let ma = v.at(q, TianMa)?;
        let trap = [QingYang, TuoLuo, TianXing, YinSha]
            .into_iter()
            .find_map(|x| v.at(q, x))
            .or_else(|| v.hua(q, HuaJi))?;
        Some([ma, trap])
    });
    if let (Some(a), Some(b)) = (decayed, trapped) {
        // 全書 卷一: the limit meets 七殺 while 祿 and 馬 are spoiled.
        if let Some(qs) = v.insur(s, QiSha) {
            let stars = join(join(a.to_vec(), b), [qs]);
            hits.hit(K::LuShuaiMaKun, s, Some(stars));
        }
    }
}

/// 祿 or 天馬 in the 三方四正 of `i`: a 祿存 anywhere in it is named before a 天馬, and either
/// before a 化祿.
fn meets(v: &V, i: PalaceIndex) -> Option<PatternStar> {
    v.insur(i, LuCun)
        .or_else(|| v.insur(i, TianMa))
        .or_else(|| v.hua_insur(i, HuaLu))
}

/// 祿 or 天馬 in palace `i` itself.
fn tight(v: &V, i: PalaceIndex) -> bool {
    v.has(i, LuCun) || v.has(i, TianMa) || v.hua(i, HuaLu).is_some()
}

/// `feng_yun_ji_hui` (大限 / 童限 view `d`; `y` is the 流年 view, `m` the 小限 palace).
fn feng_yun(d: &V, y: &V, m: PalaceIndex, hits: &mut Hits) {
    let Some(first) = meets(d, d.s) else { return };
    let key = K::FengYunJiHui;
    if let Some(second) = meets(d, m) {
        let stars = vec![first.clone(), second];
        if tight(d, d.s) && tight(d, m) {
            hits.variant(key, d.s, "same_palace", Some(stars));
        } else {
            hits.hit(key, d.s, Some(stars));
        }
    }
    if let Some(second) = meets(y, y.s) {
        let variant = if tight(d, d.s) && tight(y, y.s) {
            "yearly_same_palace"
        } else {
            "yearly"
        };
        hits.variant(key, d.s, variant, Some(vec![first, second]));
    }
}

fn run(v: &V, extra: Extra<'_>, limit: bool) -> Vec<DestinyPattern> {
    let mut hits = Hits(Vec::new());
    let s = v.s;
    let (o, prev, next) = (V::opposite(s), V::prev(s), V::next(s));
    let (career, wealth, property) = ((s + 4) % 12, (s + 8) % 12, (s + 3) % 12);
    let br = V::br(s);
    // 命宮 and 身宮.
    let cand: Vec<PalaceIndex> = std::iter::once(s).chain(v.b.filter(|&b| b != s)).collect();

    // ── Eon's original rules ─────────────────────────────────────────────
    if !(v.has(s, ZiWei) && v.has(s, TianFu)) {
        hits.hit(K::ZiFuChaoYuan, s, v.all_insur(s, &[ZiWei, TianFu]));
    }

    let found = |h: SiHuaType| v.hua_insur(s, h);
    if let (Some(lu), Some(quan), Some(ke)) = (found(HuaLu), found(HuaQuan), found(HuaKe)) {
        let special = ke.palace_idx == s && lu.palace_idx == wealth && quan.palace_idx == career;
        let variant = special.then_some("ke_soul_lu_wealth_quan_career");
        hits.push(K::SanQiJiaHui, s, variant, false, vec![lu, quan, ke]);
    }

    if let Some(stars) = v.all_insur(s, &[TaiYang, TianLiang, WenChang]) {
        if let Some(lu) = v.insur(s, LuCun) {
            hits.hit(K::YangLiangChangLu, s, Some(join(stars, [lu])));
        } else if let Some(lu) = found(HuaLu) {
            hits.variant(K::YangLiangChangLu, s, "hua_lu", Some(join(stars, [lu])));
        }
    }

    if br == WU {
        if let Some(zw) = v.at(s, ZiWei) {
            hits.push(K::JiXiangLiMing, s, None, !nosha(v, s), vec![zw]);
        }
    }

    for &p in &cand {
        if matches!(V::br(p), ZI | WU) {
            hits.hit(K::ShiZhongYinYu, p, v.at(p, JuMen).map(|x| vec![x]));
        }
    }

    if let Some(qs) = v.insur(s, QiSha) {
        let voids: Vec<_> = [DiKong, DiJie]
            .into_iter()
            .filter_map(|x| v.insur(s, x))
            .collect();
        hits.hit(K::ShaGongJieZhao, s, some(voids).map(|x| join(vec![qs], x)));
    }

    if matches!(br, YIN | SHEN) {
        let both = pair(v.maj(s, TianTong), v.maj(s, TianLiang))
            .or_else(|| pair(v.maj(s, TianJi), v.maj(s, TaiYin)));
        hits.hit(K::JiYueTongLiang, s, both);
    }
    let surround: Option<Vec<_>> = JYTL
        .into_iter()
        .map(|x| V::sur(s).into_iter().find_map(|p| v.maj(p, x)))
        .collect();
    hits.variant(K::JiYueTongLiang, s, "surround", surround);

    if ZFLWX.into_iter().any(|x| v.has(s, x)) {
        hits.hit(K::ZiFuLianWuXiang, s, v.all_insur(s, &ZFLWX));
    }

    hits.hit(K::JuRiTongGong, s, pair(v.at(s, TaiYang), v.at(s, JuMen)));
    hits.hit(K::RiYueTongGong, s, pair(v.at(s, TaiYang), v.at(s, TaiYin)));

    if let Some(mut stars) = v.jia(s, TaiYang, TaiYin) {
        let support = auspicious(v, s);
        let broken = !v.any(s, &KW).is_empty() || support.is_none();
        stars.extend(support);
        hits.push(K::RiYueJiaMing, s, None, broken, stars);
    }

    let others = [o, career, wealth];
    let lu = others.into_iter().find_map(|i| v.hua(i, HuaLu));
    let cun = others.into_iter().find_map(|i| v.at(i, LuCun));
    hits.hit(K::ShuangLuChaoYuan, s, pair(lu, cun));

    if let Some(zw) = v.at(s, ZiWei) {
        let assistants: Vec<_> = JI6.into_iter().filter_map(|x| v.insur(s, x)).collect();
        if assistants.len() >= 4 {
            hits.hit(K::BaiGuanChaoGong, s, Some(join(vec![zw], assistants)));
        }
    }

    if matches!(br, CHEN | XU) {
        hits.hit(
            K::LingChangTuoWu,
            s,
            v.all_insur(s, &[LingXing, WenChang, TuoLuo, WuQu]),
        );
    }

    if let Some(seal) = v.at(s, TianXiang) {
        let ji = [prev, next].into_iter().find_map(|i| v.hua(i, HuaJi));
        let punishment: Vec<_> = [prev, next]
            .into_iter()
            .flat_map(|i| v.any(i, &[QingYang, TuoLuo, TianXing]))
            .collect();
        if let Some(ji) = ji {
            hits.hit(
                K::XingJiJiaYin,
                s,
                some(punishment).map(|x| join(vec![seal, ji], x)),
            );
        }
    }

    if br == WU {
        if let Some(blade) = v.at(s, QingYang) {
            let p = if v.empty(s) { o } else { s };
            if let Some(both) = pair(v.at(p, TianTong), v.at(p, TaiYin)) {
                hits.hit(K::MaTouDaiJian, s, Some(join(vec![blade], both)));
            } else if let Some(wolf) = v.at(s, TanLang).filter(|x| x.si_hua == Some(HuaLu)) {
                hits.variant(K::MaTouDaiJian, s, "tanlang_lu", Some(vec![blade, wolf]));
            }
        }
    }

    if matches!(br, ZI | HAI) {
        hits.hit(K::FanShuiTaoHua, s, v.at(s, TanLang).map(|x| vec![x]));
    }

    if let (Some(ji), Some(flank)) = (v.hua(s, HuaJi), v.jia(s, QingYang, TuoLuo)) {
        hits.hit(K::YangTuoJiaJi, s, Some(join(vec![ji], flank)));
    }

    hits.hit(K::HuoLingJiaMing, s, v.jia(s, HuoXing, LingXing));
    hits.hit(K::JieKongJiaMing, s, v.jia(s, DiJie, DiKong));

    let lu_of = |i: PalaceIndex| v.hua(i, HuaLu).or_else(|| v.at(i, LuCun));
    hits.hit(K::ShuangLuShouMing, s, pair(lu_of(s), lu_of(o)));

    // ── Rules following x-iztro ──────────────────────────────────────────
    jun_chen(v, &mut hits);

    hits.hit(K::ZiFuTongGong, s, pair(v.at(s, ZiWei), v.at(s, TianFu)));

    if matches!(br, CHOU | WEI) {
        if let (Some(tf), Some(flank)) = (v.at(s, TianFu), v.jia(s, TaiYang, TaiYin)) {
            hits.hit(K::JinYuFuJia, s, Some(join(vec![tf], flank)));
        }
    }

    if let (Some(both), Some(flank)) = (
        pair(v.at(s, TianJi), v.at(s, TaiYin)),
        v.jia(s, ZiWei, TianFu),
    ) {
        hits.hit(K::ZiFuJiaMing, s, Some(join(both, flank)));
    }

    // 全書 卷三: with 劫空 or the four malefics.
    if matches!(br, MAO | YOU) && V::sur(s).into_iter().any(|p| !v.any(p, &SHA6).is_empty()) {
        hits.hit(K::JiJuMaoYou, s, pair(v.at(s, ZiWei), v.at(s, TanLang)));
    }

    for &p in &cand {
        hits.hit(
            K::ShanYinChaoGang,
            p,
            pair(v.at(p, TianJi), v.at(p, TianLiang)),
        );
    }

    if let Some(both) = pair(v.at(s, TianJi), v.at(s, JuMen)) {
        let variant = (br == YOU).then_some("you");
        hits.push(K::JiJuTongLin, s, variant, false, both.clone());
        if br == MAO {
            hits.hit(K::JiJuJuMao, s, Some(both));
        }
    }

    for (p, variant) in [(s, None), (career, Some("career"))] {
        if V::br(p) == MAO {
            if let Some(both) = pair(v.at(p, TaiYang), v.at(p, TianLiang)) {
                hits.push(K::RiZhaoLeiMen, p, variant, false, both);
            }
        }
    }

    let sun = v.insur(s, TaiYang);
    let moon = v.insur(s, TaiYin);
    let lights = |level: fn(&V, PalaceIndex, ZwdsStar) -> bool| {
        let (sun, moon) = (sun.as_ref()?, moon.as_ref()?);
        (level(v, sun.palace_idx, TaiYang) && level(v, moon.palace_idx, TaiYin))
            .then(|| vec![sun.clone(), moon.clone()])
    };
    let bright = lights(V::bright);
    let dim = lights(V::dim);
    hits.hit(K::RiYueBingMing, s, bright.clone());
    hits.hit(K::RiYueFanBei, s, dim.clone());

    hits.hit(
        K::RiYueZhaoBi,
        property,
        pair(v.at(property, TaiYang), v.at(property, TaiYin)),
    );

    if br == WU {
        if let Some(sole) = v.sole(s, TaiYang) {
            hits.push(K::JinCanGuangHui, s, None, !nosha(v, s), vec![sole]);
        }
    }

    if let (Some(dim), Some(gate)) = (dim, v.insur(s, JuMen)) {
        hits.hit(K::RiYueCangHui, s, Some(join(dim, [gate])));
    }

    // The Sun in its 丹墀 (辰巳) or the Moon in its 桂墀 (酉戌).
    let sun_seat = matches!(br, CHEN | SI) && v.bright(s, TaiYang);
    let moon_seat = matches!(br, YOU | XU) && v.bright(s, TaiYin);
    if sun_seat || moon_seat {
        hits.hit(K::DanChiGuiChi, s, bright);
    }

    if let Some(flank) = v.jia(wealth, TaiYang, TaiYin) {
        if v.any(wealth, &KW).is_empty() {
            hits.hit(
                K::RiYueJiaCai,
                wealth,
                auspicious(v, wealth).map(|x| join(flank, [x])),
            );
        }
    }

    // 全書 卷一: 武曲 in the life palace between the Sun and the Moon.
    if let (Some(wq), Some(flank)) = (v.at(s, WuQu), v.jia(s, TaiYang, TaiYin)) {
        hits.variant(K::RiYueJiaCai, s, "wu_qu_soul", Some(join(flank, [wq])));
    }

    if br == HAI {
        hits.hit(K::YueLangTianMen, s, v.at(s, TaiYin).map(|x| vec![x]));
    }

    for (p, variant) in [(s, "soul"), (property, "property")] {
        if V::br(p) == ZI {
            hits.variant(
                K::YueShengCangHai,
                p,
                variant,
                pair(v.at(p, TaiYin), v.at(p, TianTong)),
            );
        }
    }

    if br == WEI && v.empty(s) {
        if let Some(both) = pair(v.at(o, TianTong), v.at(o, JuMen)) {
            let lights = [TaiYang, TaiYin].into_iter().filter_map(|x| v.insur(s, x));
            hits.hit(K::MingZhuChuHai, s, Some(join(both, lights)));
        }
    }

    for &p in &cand {
        if matches!(V::br(p), CHOU | WEI) {
            hits.hit(K::WuTanTongXing, p, pair(v.at(p, WuQu), v.at(p, TanLang)));
        }
    }

    for &p in &cand {
        if let Some(both) = pair(v.at(p, LianZhen), v.at(p, TianXiang)) {
            let punishment = some(v.any(p, &[TianXing, QingYang]));
            hits.hit(K::XingQiuJiaYin, p, punishment.map(|x| join(both, x)));
        }
    }

    if let Some(void) = v.any(s, &KW).into_iter().next() {
        if let Some(star) = v.at(s, LianZhen) {
            hits.hit(K::ShengBuFengShi, s, Some(vec![star, void.clone()]));
        }
        if let Some(star) = v.at(s, PoJun) {
            hits.variant(K::ShengBuFengShi, s, "pojun", Some(vec![star, void]));
        }
    }

    if matches!(br, WEI | SHEN) {
        if let Some(star) = v.at(s, LianZhen) {
            let broken = V::sur(s).into_iter().any(|i| !v.any(i, &SHA6).is_empty());
            hits.push(K::XiongSuChaoYuan, s, None, broken, vec![star]);
        }
    }

    if let Some(both) = pair(v.at(career, TianFu), v.at(wealth, TianXiang)) {
        let variant = v.empty(s).then_some("soul_empty");
        hits.push(K::FuXiangChaoYuan, s, variant, false, both);
    }

    for (key, fire) in [(K::HuoTan, HuoXing), (K::LingTan, LingXing)] {
        if let Some(both) = pair(v.at(s, TanLang), v.insur(s, fire)) {
            let variant = (!v.has(s, fire)).then_some("surround");
            hits.push(key, s, variant, false, both);
        }
    }

    for &p in &cand {
        if v.dim(p, TianLiang) {
            hits.hit(
                K::LiangMaPiaoDang,
                p,
                pair(v.at(p, TianLiang), v.at(p, TianMa)),
            );
        }
    }

    for &p in &cand {
        if !v.any(p, &SPL).is_empty() {
            hits.hit(K::ShaPoLang, p, v.all_insur(p, &SPL));
        }
    }

    if let Some(star) = v.at(s, QiSha) {
        let variant = match br {
            ZI | YIN => Some("yang_dou"),
            WU | SHEN => Some("chao_dou"),
            _ => None,
        };
        if let Some(variant) = variant {
            hits.variant(K::QiShaChaoDou, s, variant, Some(vec![star]));
        }
    }

    if matches!(br, ZI | WU) {
        hits.hit(K::YingXingRuMiao, s, v.at(s, PoJun).map(|x| vec![x]));
    }

    if matches!(br, YIN | MAO) {
        hits.hit(
            K::ZhongShuiChaoDong,
            s,
            pair(v.at(s, PoJun), v.at(s, WenQu)),
        );
    }

    if limit {
        lu_shuai_ma_kun(v, &mut hits);
    }

    // The 三方四正 of the life palace and the body palace.
    let mut read_from_life = V::sur(s).to_vec();
    read_from_life.extend(v.b.filter(|b| !V::sur(s).contains(b)));
    read_from_life.sort_unstable();

    for &i in &read_from_life {
        hits.hit(K::LuMaJiaoChi, i, pair(v.at(i, LuCun), v.at(i, TianMa)));
    }
    hits.variant(
        K::LuMaJiaoChi,
        s,
        "surround",
        v.all_insur(s, &[LuCun, TianMa]),
    );

    match (v.at(s, LuCun), v.hua(s, HuaLu)) {
        (Some(cun), Some(lu)) => hits.hit(K::LuHeYuanYang, s, Some(vec![cun, lu])),
        (Some(cun), None) => hits.variant(
            K::LuHeYuanYang,
            s,
            "opposite",
            v.hua(o, HuaLu).map(|lu| vec![cun, lu]),
        ),
        (None, Some(lu)) => hits.variant(
            K::LuHeYuanYang,
            s,
            "opposite",
            v.at(o, LuCun).map(|cun| vec![lu, cun]),
        ),
        (None, None) => {}
    }

    let hidden = V::hidden(s);
    let open_hidden = pair(v.at(s, LuCun), v.hua(hidden, HuaLu))
        .or_else(|| pair(v.hua(s, HuaLu), v.at(hidden, LuCun)));
    hits.hit(K::MingLuAnLu, s, open_hidden);

    for &i in &read_from_life {
        let all = [LuCun, TianMa, TianXiang]
            .into_iter()
            .map(|x| v.at(i, x))
            .collect::<Option<Vec<_>>>();
        if let Some(stars) = all {
            let broken = !v.any(i, &KW).is_empty();
            hits.push(K::LuMaPeiYin, i, None, broken, stars);
        }
    }

    if let Some(both) = pair(v.at(s, LuCun), v.hua(s, HuaLu)) {
        hits.hit(
            K::LiangChongHuaGai,
            s,
            some(v.any(s, &[DiKong, DiJie])).map(|x| join(both.clone(), x)),
        );
        hits.variant(
            K::LiangChongHuaGai,
            s,
            "kong_yao",
            some(v.any(s, &[TianKong, JieKong, XunKong])).map(|x| join(both, x)),
        );
    }

    if let Extra::Decadal { yearly, minor } = extra {
        feng_yun(v, yearly, minor, &mut hits);
    }

    if let Some(both) = pair(v.at(prev, TuoLuo), v.at(next, QingYang)) {
        hits.hit(K::YangTuoJiaMing, s, Some(join(both, v.at(s, LuCun))));
    }

    for &p in &cand {
        hits.hit(K::ZuoYouTongGong, p, pair(v.at(p, ZuoFu), v.at(p, YouBi)));
    }

    hits.hit(K::ZuoYouJiaMing, s, v.jia(s, ZuoFu, YouBi));

    if let Some(star) = v.at(s, ZiWei) {
        if let Some(both) = v.all_insur(s, &[ZuoFu, YouBi]) {
            hits.variant(K::FuBiGongZhu, s, "surround", Some(join(vec![star], both)));
        } else {
            let flank = v.jia(s, ZuoFu, YouBi);
            hits.variant(K::FuBiGongZhu, s, "jia", flank.map(|x| join(vec![star], x)));
        }
    }

    hits.hit(K::KuiYueJiaMing, s, v.jia(s, TianKui, TianYue));

    let axis = pair(v.at(s, TianKui), v.at(o, TianYue))
        .or_else(|| pair(v.at(s, TianYue), v.at(o, TianKui)));
    hits.hit(K::ZuoGuiXiangGui, s, axis);

    if let (Some(cun), Some(void)) = (v.at(s, LuCun), v.any(s, &KW).into_iter().next()) {
        let attack = [DiKong, DiJie].into_iter().find_map(|x| v.insur(s, x));
        hits.hit(K::LuFengLiangSha, s, attack.map(|x| vec![cun, void, x]));
    }

    for &p in &cand {
        if matches!(V::br(p), CHOU | WEI) {
            hits.hit(K::WenGuiWenHua, p, pair(v.at(p, WenChang), v.at(p, WenQu)));
        }
    }

    let literary = v.all_insur(s, &[WenChang, WenQu]);
    let literary_flank = v.jia(s, WenChang, WenQu);
    if let Some(stars) = literary.clone() {
        hits.push(K::WenXingChaoMing, s, None, !nosha(v, s), stars);
    }
    if let Some(stars) = literary_flank.clone() {
        hits.push(K::ChangQuJiaMing, s, None, !nosha(v, s), stars);
    }
    hits.variant(K::WenXingAnGong, s, "jia", literary_flank);
    hits.variant(
        K::WenXingAnGong,
        s,
        "opposite",
        pair(v.at(o, WenChang), v.at(o, WenQu)),
    );
    hits.variant(K::WenXingAnGong, s, "surround", literary);

    hits.hit(
        K::QuanLuShengFeng,
        s,
        pair(v.bright_hua(s, HuaQuan), v.bright_hua(s, HuaLu)),
    );

    if let Some(ke) = v.hua(s, HuaKe) {
        if let Some(cun) = v.at(hidden, LuCun) {
            hits.hit(K::KeMingAnLu, s, Some(vec![ke.clone(), cun]));
        }
        if let Some(lu) = v.hua(hidden, HuaLu) {
            hits.variant(K::KeMingAnLu, s, "hua_lu", Some(vec![ke, lu]));
        }
    }

    const GOOD: [SiHuaType; 3] = [HuaLu, HuaQuan, HuaKe];
    let flanked = GOOD.into_iter().find_map(|a| {
        GOOD.into_iter()
            .filter(|&b| b != a)
            .find_map(|b| pair(v.hua(prev, a), v.hua(next, b)))
    });
    hits.hit(K::KeQuanLuJia, s, flanked);

    if let Some(ke) = v.hua(s, HuaKe) {
        let quan = [o, career, wealth]
            .into_iter()
            .find_map(|p| v.hua(p, HuaQuan));
        if let Some(quan) = quan {
            let stars = vec![ke, quan];
            let lu = V::sur(s)
                .into_iter()
                .find_map(|p| v.hua(p, HuaLu).or_else(|| v.at(p, LuCun)));
            match lu {
                Some(lu) => hits.variant(K::JiaDiDengYong, s, "complete", Some(join(stars, [lu]))),
                None => hits.hit(K::JiaDiDengYong, s, Some(stars)),
            }
        }
    }

    hits.0
}
