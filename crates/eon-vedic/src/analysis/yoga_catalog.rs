//! The classical yoga rules as a static table.
//!
//! Each entry's expression is the implemented definition and the cited verse is
//! its source. Several are compact readings of longer verses, notably `bheri`,
//! `sharada`, `matsya`, `kurma`, `chamara_bphs`, `kahala_bphs`, `shankha_bphs`
//! and `pushkala`. Houses are whole-sign houses counted from the ascendant sign
//! and sign lords are the classical seven.
//!
//! Sources: Brihat Parashara Hora Shastra (BPHS), Mantreswara's Phaladeepika
//! and Kalyana Varma's Saravali. Verse numbers follow the Santhanam BPHS; other
//! editions differ by a few verses.

use crate::core::chart::VedicChart;
use crate::core::planets::VedicPlanet::{
    self, Jupiter as Ju, Ketu as Ke, Mars as Ma, Mercury as Me, Moon as Mo, Rahu as Ra,
    Saturn as Sa, Sun as Su, Venus as Ve,
};
use eon_core::Gender;
use serde::{Deserialize, Serialize};

/// Family of a yoga result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum YogaCategory {
    /// A rule that predates the classical catalog.
    #[default]
    Legacy,
    NabhasaAshraya,
    NabhasaDala,
    NabhasaAkriti,
    NabhasaSankhya,
    Lunar,
    Solar,
    Lagna,
    Named,
    Raja,
    Dhana,
    Daridra,
    BhavaShubha,
    BhavaAshubha,
}

use YogaCategory::{
    BhavaAshubha, BhavaShubha, Daridra, Dhana, Lagna, Lunar, NabhasaAkriti, NabhasaAshraya,
    NabhasaDala, NabhasaSankhya, Named, Raja, Solar,
};

/// The grahas bound by a rule that holds.
type Found = Option<Vec<VedicPlanet>>;

pub(crate) struct CatalogRule {
    pub id: &'static str,
    pub name: &'static str,
    pub category: YogaCategory,
    pub source: &'static str,
    pub description: &'static str,
    /// House of a bhava yoga, 0 for every other rule.
    house: u8,
    eval: fn(&Facts) -> Found,
}

/// A rule that holds in a chart.
pub(crate) struct CatalogHit {
    pub rule: &'static CatalogRule,
    /// Deduplicated, in the order Su, Mo, Ma, Me, Ju, Ve, Sa, Ra, Ke.
    pub planets: Vec<VedicPlanet>,
    /// An Ashraya yoga outranked by a Dala or Akriti yoga (Saravali 21.7).
    pub superseded: bool,
    /// For bhava yogas, whether malefics occupy or aspect the house.
    pub afflicted: Option<bool>,
}

const S7: [VedicPlanet; 7] = [Su, Mo, Ma, Me, Ju, Ve, Sa];
/// Grahas that count around the Sun and the Moon.
const X: [VedicPlanet; 5] = [Ma, Me, Ju, Ve, Sa];
const MERCURY_JUPITER_VENUS: [VedicPlanet; 3] = [Me, Ju, Ve];
const KENDRAS: [u8; 4] = [1, 4, 7, 10];
const TRIKONAS: [u8; 3] = [1, 5, 9];
const KENDRAS_AND_TRIKONAS: [u8; 6] = [1, 4, 5, 7, 9, 10];
const DUSTHANAS: [u8; 3] = [6, 8, 12];
const UPACHAYAS: [u8; 4] = [3, 6, 10, 11];

/// House from `base` to `sign`, both signs 1..=12.
fn frm(base: u8, sign: u8) -> u8 {
    (sign + 12 - base) % 12 + 1
}

/// The `n`-th sign from `sign`, `sign` itself being the first.
fn nth_sign(sign: u8, n: u8) -> u8 {
    (sign + n - 2) % 12 + 1
}

/// A set of houses as a bit mask.
fn houses(list: &[u8]) -> u16 {
    list.iter().fold(0, |mask, house| mask | 1 << house)
}

/// `length` consecutive houses starting at `first`.
fn run(first: u8, length: u8) -> u16 {
    (0..length).fold(0, |mask, i| mask | 1 << nth_sign(first, i + 1))
}

fn index(planet: VedicPlanet) -> usize {
    match planet {
        Su => 0,
        Mo => 1,
        Ma => 2,
        Me => 3,
        Ju => 4,
        Ve => 5,
        Sa => 6,
        Ra => 7,
        _ => 8,
    }
}

#[derive(Clone, Copy, Default)]
struct Graha {
    sign: u8,
    navamsa: u8,
    combust: bool,
}

/// What the rules read from a chart. Method names follow the rule notation:
/// `sg` sign, `h` house, `l` house lord.
struct Facts {
    lagna: u8,
    grahas: [Graha; 9],
    /// Jupiter, Venus, the waxing Moon and an unafflicted Mercury.
    benefics: Vec<VedicPlanet>,
    /// The other grahas of the seven.
    malefics: Vec<VedicPlanet>,
    /// `malefics` with Rahu and Ketu.
    malefics_and_nodes: Vec<VedicPlanet>,
    day: bool,
    gender: Option<Gender>,
}

impl Facts {
    /// `None` unless the chart holds all nine grahas.
    fn new(chart: &VedicChart, gender: Option<Gender>) -> Option<Self> {
        let mut grahas = [Graha::default(); 9];
        let mut longitudes = [0.0; 9];
        for planet in VedicPlanet::GRAHAS {
            let position = chart.planets.iter().find(|p| p.planet == planet)?;
            grahas[index(planet)] = Graha {
                sign: position.rasi,
                navamsa: position.navamsa_rasi,
                combust: position.is_combust,
            };
            longitudes[index(planet)] = position.sidereal_deg;
        }
        let sign = |planet| grahas[index(planet)].sign;
        let waxing = (longitudes[index(Mo)] - longitudes[index(Su)]).rem_euclid(360.0) < 180.0;
        let mercury_afflicted = [Su, Ma, Sa, Ra, Ke]
            .into_iter()
            .any(|p| sign(p) == sign(Me))
            || (!waxing && sign(Mo) == sign(Me));
        let (benefics, malefics): (Vec<_>, Vec<_>) =
            S7.into_iter().partition(|&planet| match planet {
                Ju | Ve => true,
                Mo => waxing,
                Me => !mercury_afflicted,
                _ => false,
            });
        let mut malefics_and_nodes = malefics.clone();
        malefics_and_nodes.extend([Ra, Ke]);
        Some(Self {
            lagna: chart.ascendant.rasi,
            grahas,
            benefics,
            malefics,
            malefics_and_nodes,
            day: chart.panchanga.is_day_birth,
            gender,
        })
    }

    fn sg(&self, p: VedicPlanet) -> u8 {
        self.grahas[index(p)].sign
    }

    fn h(&self, p: VedicPlanet) -> u8 {
        frm(self.lagna, self.sg(p))
    }

    /// Sign of the `n`-th house.
    fn hs(&self, n: u8) -> u8 {
        nth_sign(self.lagna, n)
    }

    /// Lord of the `n`-th house.
    fn l(&self, n: u8) -> VedicPlanet {
        VedicPlanet::get_ruler_of(self.hs(n))
    }

    /// Lord of the sign `p` occupies.
    fn dispositor(&self, p: VedicPlanet) -> VedicPlanet {
        VedicPlanet::get_ruler_of(self.sg(p))
    }

    fn in_house(&self, p: VedicPlanet, list: &[u8]) -> bool {
        list.contains(&self.h(p))
    }

    fn own(&self, p: VedicPlanet) -> bool {
        !matches!(p, Ra | Ke) && self.dispositor(p) == p
    }

    fn exalted(&self, p: VedicPlanet) -> bool {
        self.sg(p) == p.exaltation_rasi()
    }

    fn debilitated(&self, p: VedicPlanet) -> bool {
        self.sg(p) == p.debilitation_rasi()
    }

    /// In the moolatrikona sign.
    fn mt(&self, p: VedicPlanet) -> bool {
        let sign = match p {
            Su => 5,
            Mo => 2,
            Ma => 1,
            Me => 6,
            Ju => 9,
            Ve => 7,
            Sa => 11,
            _ => return false,
        };
        self.sg(p) == sign
    }

    fn combust(&self, p: VedicPlanet) -> bool {
        self.grahas[index(p)].combust
    }

    fn strong(&self, p: VedicPlanet) -> bool {
        (self.exalted(p) || self.own(p) || self.mt(p)) && !self.combust(p)
    }

    fn own_or_exalted(&self, p: VedicPlanet) -> bool {
        self.own(p) || self.exalted(p)
    }

    /// In an exalted, own or friendly sign.
    fn dignified(&self, p: VedicPlanet) -> bool {
        self.own_or_exalted(p) || p.naisargika_relation(self.dispositor(p)) == 1
    }

    fn enemy_sign(&self, p: VedicPlanet) -> bool {
        p.naisargika_relation(self.dispositor(p)) == -1
    }

    /// In the sign of a natural friend that is also a temporal friend.
    fn great_friend_sign(&self, p: VedicPlanet) -> bool {
        let lord = self.dispositor(p);
        lord != p
            && p.naisargika_relation(lord) == 1
            && [2, 3, 4, 10, 11, 12].contains(&frm(self.sg(p), self.sg(lord)))
    }

    /// Graha drishti of `a` on a sign; the nodes cast none.
    fn asp(&self, a: VedicPlanet, sign: u8) -> bool {
        let aspects: &[u8] = match a {
            Ma => &[4, 7, 8],
            Ju => &[5, 7, 9],
            Sa => &[3, 7, 10],
            Ra | Ke => &[],
            _ => &[7],
        };
        aspects.contains(&frm(self.sg(a), sign))
    }

    fn conj(&self, a: VedicPlanet, b: VedicPlanet) -> bool {
        a != b && self.sg(a) == self.sg(b)
    }

    /// `target` is joined or aspected by `by`.
    fn ja(&self, target: VedicPlanet, by: VedicPlanet) -> bool {
        target != by && (self.conj(target, by) || self.asp(by, self.sg(target)))
    }

    fn exchange(&self, a: VedicPlanet, b: VedicPlanet) -> bool {
        a != b && self.dispositor(a) == b && self.dispositor(b) == a
    }

    /// Mutual kendra.
    fn mk(&self, a: VedicPlanet, b: VedicPlanet) -> bool {
        KENDRAS.contains(&frm(self.sg(a), self.sg(b)))
    }

    /// The grahas of `set` that satisfy `test`.
    fn pick(&self, set: &[VedicPlanet], test: impl Fn(VedicPlanet) -> bool) -> Vec<VedicPlanet> {
        set.iter().copied().filter(|&p| test(p)).collect()
    }

    /// The grahas of `set` standing in the `n`-th house from the sign of `base`.
    fn from(&self, base: VedicPlanet, set: &[VedicPlanet], n: &[u8]) -> Vec<VedicPlanet> {
        self.pick(set, |p| n.contains(&frm(self.sg(base), self.sg(p))))
    }

    fn occupants(&self, set: &[VedicPlanet], n: &[u8]) -> Vec<VedicPlanet> {
        self.pick(set, |p| self.in_house(p, n))
    }

    /// Houses occupied by the seven grahas.
    fn occupied_houses(&self) -> u16 {
        S7.into_iter().fold(0, |mask, p| mask | 1 << self.h(p))
    }

    fn occupied_signs(&self) -> u32 {
        S7.into_iter()
            .fold(0u16, |mask, p| mask | 1 << self.sg(p))
            .count_ones()
    }

    // Nabhasa yogas involve all seven grahas.

    fn ashraya(&self, modality: u8) -> Found {
        when(
            S7.into_iter().all(|p| (self.sg(p) - 1) % 3 == modality),
            &S7,
        )
    }

    /// Three kendras held by one side and none by the other.
    fn dala(&self, side: &[VedicPlanet], other: &[VedicPlanet]) -> Found {
        let held = self
            .occupants(side, &KENDRAS)
            .into_iter()
            .fold(0u16, |mask, p| mask | 1 << self.h(p));
        when(
            held.count_ones() >= 3 && self.occupants(other, &KENDRAS).is_empty(),
            &S7,
        )
    }

    fn pattern(&self, patterns: &[u16]) -> Found {
        when(patterns.contains(&self.occupied_houses()), &S7)
    }

    /// Benefics all in one pair of houses and malefics all in another.
    fn split(&self, benefic_houses: &[u8], malefic_houses: &[u8]) -> Found {
        when(
            !self.benefics.is_empty()
                && !self.malefics.is_empty()
                && self
                    .benefics
                    .iter()
                    .all(|&p| self.in_house(p, benefic_houses))
                && self
                    .malefics
                    .iter()
                    .all(|&p| self.in_house(p, malefic_houses)),
            &S7,
        )
    }

    fn sankhya(&self, signs: u32) -> Found {
        when(self.occupied_signs() == signs, &S7)
    }

    // Yogas from the Moon and the Sun.

    /// Grahas in the 2nd and in the 12th from `base`.
    fn flanks(&self, base: VedicPlanet) -> (Vec<VedicPlanet>, Vec<VedicPlanet>) {
        (self.from(base, &X, &[2]), self.from(base, &X, &[12]))
    }

    /// Only the flank in the given house (2 or 12) of `base` is occupied.
    fn one_flank(&self, base: VedicPlanet, house: u8) -> Found {
        let (second, twelfth) = self.flanks(base);
        let (held, empty) = if house == 2 {
            (second, twelfth)
        } else {
            (twelfth, second)
        };
        (!held.is_empty() && empty.is_empty()).then(|| with(&[base], held))
    }

    fn both_flanks(&self, base: VedicPlanet) -> Found {
        let (second, twelfth) = self.flanks(base);
        (!second.is_empty() && !twelfth.is_empty())
            .then(|| with(&[base], [second, twelfth].concat()))
    }

    fn any_from_moon(&self, n: &[u8]) -> Found {
        let found = self.from(Mo, &MERCURY_JUPITER_VENUS, n);
        (!found.is_empty()).then(|| with(&[Mo], found))
    }

    fn moon_from_sun(&self, n: &[u8]) -> Found {
        when(n.contains(&frm(self.sg(Su), self.sg(Mo))), &[Su, Mo])
    }

    // Lagna and its flanks.

    /// `side` occupies the house and `other` does not.
    fn held_by(&self, side: &[VedicPlanet], other: &[VedicPlanet], house: u8) -> bool {
        !self.occupants(side, &[house]).is_empty() && self.occupants(other, &[house]).is_empty()
    }

    /// Every house of `list` is held by `side` and free of `other`.
    fn hemmed(&self, side: &[VedicPlanet], other: &[VedicPlanet], list: &[u8]) -> Found {
        list.iter()
            .all(|&n| self.held_by(side, other, n))
            .then(|| self.occupants(side, list))
    }

    // Named yogas.

    /// Every house of `list`, counted from the sign of `base`, holds Mercury,
    /// Jupiter or Venus.
    fn around(&self, base: VedicPlanet, list: &[u8]) -> Found {
        list.iter()
            .all(|&n| !self.from(base, &MERCURY_JUPITER_VENUS, &[n]).is_empty())
            .then(|| with(&[base], self.from(base, &MERCURY_JUPITER_VENUS, list)))
    }

    /// Mercury, Jupiter and Venus between them occupy every house of `list`.
    fn garland(&self, list: &[u8]) -> Found {
        list.iter()
            .all(|&n| !self.occupants(&MERCURY_JUPITER_VENUS, &[n]).is_empty())
            .then(|| self.occupants(&MERCURY_JUPITER_VENUS, list))
    }

    /// All three grahas dignified in a kendra or trikona.
    fn three_dignified(&self, set: [VedicPlanet; 3]) -> Found {
        when(
            set.into_iter()
                .all(|p| self.in_house(p, &KENDRAS_AND_TRIKONAS) && self.dignified(p)),
            &set,
        )
    }

    /// The lord is own or exalted in a kendra or trikona.
    fn powerful_in_angle(&self, p: VedicPlanet) -> Found {
        when(
            self.own_or_exalted(p) && self.in_house(p, &KENDRAS_AND_TRIKONAS),
            &[p],
        )
    }

    // Bhava yogas.

    /// Benefics occupying or aspecting the house, out of `set`.
    fn influencing(&self, set: &[VedicPlanet], n: u8) -> Vec<VedicPlanet> {
        self.pick(set, |p| self.h(p) == n || self.asp(p, self.hs(n)))
    }

    fn bhava_shubha(&self, n: u8) -> Found {
        let lord = self.l(n);
        let lord_good = !self.in_house(lord, &DUSTHANAS)
            && (self.in_house(lord, &KENDRAS_AND_TRIKONAS)
                || (self.own_or_exalted(lord) && !self.combust(lord)));
        let benefics = self.influencing(&self.benefics, n);
        (lord_good && !benefics.is_empty()).then(|| with(&[lord], benefics))
    }

    fn bhava_ashubha(&self, n: u8) -> Found {
        let lord = self.l(n);
        when(self.in_house(lord, &DUSTHANAS), &[lord])
    }

    /// `house` lord and the lagna lord exchanged between lagna and `house`, with
    /// the lord of `house` joined or aspected by the 2nd or 7th lord.
    fn penury_exchange(&self, house: u8, house_of_lagna_lord: u8) -> Found {
        let (lagna_lord, lord) = (self.l(1), self.l(house));
        let marakas = self.pick(&[self.l(2), self.l(7)], |m| m != lord && self.ja(lord, m));
        (self.h(lagna_lord) == house_of_lagna_lord && self.h(lord) == 1 && !marakas.is_empty())
            .then(|| with(&[lagna_lord, lord], marakas))
    }

    /// Every graha of `placed` is in its house.
    fn placed(&self, placed: &[(VedicPlanet, u8)]) -> Found {
        placed
            .iter()
            .all(|&(p, house)| self.h(p) == house)
            .then(|| placed.iter().map(|&(p, _)| p).collect())
    }

    /// The lord of the 5th is the lord of one of `signs` and the placements hold.
    fn fifth_wealth(&self, signs: &[u8], placed: &[(VedicPlanet, u8)]) -> Found {
        signs
            .contains(&self.hs(5))
            .then(|| self.placed(placed))
            .flatten()
    }

    /// `p` in the lagna, joined or aspected by every graha of `by`.
    fn lagna_wealth(&self, condition: bool, p: VedicPlanet, by: &[VedicPlanet]) -> Found {
        (condition && self.h(p) == 1 && by.iter().all(|&other| self.ja(p, other)))
            .then(|| with(&[p], by.to_vec()))
    }

    // Named rules with more than one branch.

    fn gaja_kesari(&self) -> Found {
        let with_moon = self.mk(Mo, Ju);
        let supporters = self.pick(&self.benefics, |x| x != Ju && self.ja(Ju, x));
        let holds = (self.in_house(Ju, &KENDRAS) || with_moon)
            && !supporters.is_empty()
            && !self.debilitated(Ju)
            && !self.combust(Ju)
            && !self.enemy_sign(Ju);
        holds.then(|| {
            let moon: &[VedicPlanet] = if with_moon { &[Mo, Ju] } else { &[Ju] };
            with(moon, supporters)
        })
    }

    fn amala(&self) -> Found {
        let tenth = |base: u8| {
            let in_tenth = |set: &[VedicPlanet]| self.pick(set, |p| frm(base, self.sg(p)) == 10);
            let benefics = in_tenth(&self.benefics);
            (!benefics.is_empty() && in_tenth(&self.malefics_and_nodes).is_empty())
                .then_some(benefics)
        };
        let from_lagna = tenth(self.lagna);
        let from_moon = tenth(self.sg(Mo)).map(|found| with(&[Mo], found));
        either(from_lagna, from_moon)
    }

    fn kahala_bphs(&self) -> Found {
        let (first, fourth, tenth) = (self.l(1), self.l(4), self.l(10));
        either(
            when(
                fourth != Ju && self.mk(fourth, Ju) && self.strong(first),
                &[fourth, Ju, first],
            ),
            when(
                self.own_or_exalted(fourth) && self.conj(fourth, tenth),
                &[fourth, tenth],
            ),
        )
    }

    fn chamara_bphs(&self) -> Found {
        let first = self.l(1);
        let exalted_lord = when(
            self.exalted(first)
                && self.in_house(first, &KENDRAS)
                && first != Ju
                && self.asp(Ju, self.sg(first)),
            &[first, Ju],
        );
        let pairs: Vec<VedicPlanet> = [1, 7, 9, 10]
            .into_iter()
            .map(|n| self.occupants(&self.benefics, &[n]))
            .filter(|found| found.len() >= 2)
            .flatten()
            .collect();
        either(exalted_lord, (!pairs.is_empty()).then_some(pairs))
    }

    fn shankha_bphs(&self) -> Found {
        let (first, fifth, sixth) = (self.l(1), self.l(5), self.l(6));
        let (ninth, tenth) = (self.l(9), self.l(10));
        either(
            when(
                self.strong(first) && fifth != sixth && self.mk(fifth, sixth),
                &[first, fifth, sixth],
            ),
            when(
                self.conj(first, tenth)
                    && matches!(self.sg(first), 1 | 4 | 7 | 10)
                    && self.strong(ninth),
                &[first, tenth, ninth],
            ),
        )
    }

    fn bheri(&self) -> Found {
        let (first, ninth) = (self.l(1), self.l(9));
        let strong_ninth = self.strong(ninth);
        let filled = [1, 2, 7, 12]
            .into_iter()
            .all(|n| !self.occupants(&S7, &[n]).is_empty());
        either(
            (filled && strong_ninth).then(|| with(&[ninth], self.occupants(&S7, &[1, 2, 7, 12]))),
            when(
                strong_ninth
                    && [Ve, Ju, first]
                        .into_iter()
                        .all(|p| self.in_house(p, &KENDRAS)),
                &[Ve, Ju, first, ninth],
            ),
        )
    }

    fn mridanga(&self) -> Found {
        let first = self.l(1);
        when(
            self.strong(first)
                && S7
                    .into_iter()
                    .filter(|&p| p != first)
                    .all(|p| self.in_house(p, &KENDRAS_AND_TRIKONAS) || self.own_or_exalted(p)),
            &S7,
        )
    }

    fn sharada(&self) -> Found {
        let tenth = self.l(10);
        let first_branch = when(
            self.h(tenth) == 5 && self.in_house(Me, &KENDRAS) && self.sg(Su) == 5,
            &[tenth, Me, Su],
        );
        let from_moon = self.from(Mo, &[Ju, Me], &[5, 9]);
        let second_branch =
            (!from_moon.is_empty() && self.h(Ma) == 11).then(|| with(&[Mo, Ma], from_moon));
        either(first_branch, second_branch)
    }

    fn matsya(&self) -> Found {
        let (benefics, malefics) = (&self.benefics, &self.malefics_and_nodes);
        let holds = [1, 9]
            .into_iter()
            .all(|n| self.held_by(benefics, malefics, n))
            && !self.occupants(benefics, &[5]).is_empty()
            && !self.occupants(malefics, &[5]).is_empty()
            && [4, 8]
                .into_iter()
                .all(|n| self.held_by(malefics, benefics, n));
        holds.then(|| {
            with(
                &self.occupants(benefics, &[1, 5, 9]),
                self.occupants(malefics, &[4, 5, 8]),
            )
        })
    }

    fn kurma(&self) -> Found {
        let benefics = self.pick(&self.benefics, |p| self.dignified(p));
        let malefics = self.pick(&self.malefics_and_nodes, |p| self.own_or_exalted(p));
        let holds = [5, 6, 7]
            .into_iter()
            .all(|n| !self.occupants(&benefics, &[n]).is_empty())
            && [3, 11, 1]
                .into_iter()
                .all(|n| !self.occupants(&malefics, &[n]).is_empty());
        holds.then(|| {
            with(
                &self.occupants(&benefics, &[5, 6, 7]),
                self.occupants(&malefics, &[3, 11, 1]),
            )
        })
    }

    fn kusuma(&self) -> Found {
        let companions = self.pick(&self.benefics, |b| b != Mo && self.conj(Mo, b));
        let holds = (self.lagna - 1) % 3 == 1
            && self.in_house(Ve, &KENDRAS)
            && self.in_house(Mo, &TRIKONAS)
            && !companions.is_empty()
            && self.h(Sa) == 10;
        holds.then(|| with(&[Ve, Mo, Sa], companions))
    }

    /// The dispositor chain of the lagna lord, ending in its navamsa lord.
    fn dispositor_chain(&self) -> [VedicPlanet; 3] {
        let first = self.dispositor(self.l(1));
        let second = self.dispositor(first);
        let third = VedicPlanet::get_ruler_of(self.grahas[index(second)].navamsa);
        [first, second, third]
    }

    fn kalpadruma(&self) -> Found {
        let [first, second, third] = self.dispositor_chain();
        let chain = [self.l(1), first, second, third];
        when(
            chain
                .into_iter()
                .all(|p| self.in_house(p, &KENDRAS_AND_TRIKONAS) || self.exalted(p)),
            &chain,
        )
    }

    fn vasumat(&self) -> Found {
        let all = |found: Vec<VedicPlanet>| found.len() == MERCURY_JUPITER_VENUS.len();
        let from_lagna = all(self.occupants(&MERCURY_JUPITER_VENUS, &UPACHAYAS));
        let from_moon = all(self.from(Mo, &MERCURY_JUPITER_VENUS, &UPACHAYAS));
        either(
            when(from_lagna, &MERCURY_JUPITER_VENUS),
            when(from_moon, &[Mo, Me, Ju, Ve]),
        )
    }

    fn pushkala(&self) -> Found {
        let first = self.l(1);
        let moon_lord = self.dispositor(Mo);
        let witnesses = self.pick(&self.benefics, |b| {
            self.strong(b) && self.asp(b, self.lagna)
        });
        let holds = moon_lord != first
            && self.conj(moon_lord, first)
            && (self.in_house(moon_lord, &KENDRAS) || self.great_friend_sign(moon_lord))
            && !witnesses.is_empty();
        holds.then(|| with(&[moon_lord, first], witnesses))
    }

    fn mahabhagya(&self) -> Found {
        let parity = |odd: u8| {
            [self.sg(Su), self.sg(Mo), self.lagna]
                .iter()
                .all(|s| s % 2 == odd)
        };
        let holds = match self.gender? {
            Gender::Male => self.day && parity(1),
            Gender::Female => !self.day && parity(0),
        };
        when(holds, &[Su, Mo])
    }

    fn lagnadhi(&self) -> Found {
        let benefics = self.occupants(&self.benefics, &[7, 8]);
        let free = self.occupants(&self.malefics_and_nodes, &[7, 8]).is_empty()
            && !self
                .malefics_and_nodes
                .iter()
                .any(|&m| benefics.iter().any(|&b| self.asp(m, self.sg(b))));
        (free && !benefics.is_empty()).then_some(benefics)
    }
}

fn when(condition: bool, planets: &[VedicPlanet]) -> Found {
    condition.then(|| planets.to_vec())
}

fn with(first: &[VedicPlanet], rest: Vec<VedicPlanet>) -> Vec<VedicPlanet> {
    let mut all = first.to_vec();
    all.extend(rest);
    all
}

/// The grahas of whichever branches hold.
fn either(a: Found, b: Found) -> Found {
    match (a, b) {
        (Some(a), Some(b)) => Some(with(&a, b)),
        (a, b) => a.or(b),
    }
}

/// Every rule that holds, in table order. Charts missing a graha yield nothing.
pub(crate) fn evaluate(chart: &VedicChart, gender: Option<Gender>) -> Vec<CatalogHit> {
    let Some(facts) = Facts::new(chart, gender) else {
        return Vec::new();
    };
    let mut hits: Vec<CatalogHit> = RULES
        .iter()
        .filter_map(|rule| {
            let found = (rule.eval)(&facts)?;
            Some(CatalogHit {
                rule,
                planets: VedicPlanet::GRAHAS
                    .into_iter()
                    .filter(|graha| found.contains(graha))
                    .collect(),
                superseded: false,
                afflicted: (rule.house > 0).then(|| {
                    !facts
                        .influencing(&facts.malefics_and_nodes, rule.house)
                        .is_empty()
                }),
            })
        })
        .collect();

    // BPHS 35.16-17: Sankhya applies only when no other Nabhasa yoga holds.
    let has = |hits: &[CatalogHit], categories: &[YogaCategory]| {
        hits.iter()
            .any(|hit| categories.contains(&hit.rule.category))
    };
    if has(&hits, &[NabhasaAshraya, NabhasaDala, NabhasaAkriti]) {
        hits.retain(|hit| hit.rule.category != NabhasaSankhya);
    }
    if has(&hits, &[NabhasaDala, NabhasaAkriti]) {
        for hit in &mut hits {
            hit.superseded = hit.rule.category == NabhasaAshraya;
        }
    }
    hits
}

const fn rule(
    id: &'static str,
    name: &'static str,
    category: YogaCategory,
    source: &'static str,
    description: &'static str,
    eval: fn(&Facts) -> Found,
) -> CatalogRule {
    CatalogRule {
        id,
        name,
        category,
        source,
        description,
        house: 0,
        eval,
    }
}

const fn bhava(
    id: &'static str,
    name: &'static str,
    category: YogaCategory,
    house: u8,
    description: &'static str,
    eval: fn(&Facts) -> Found,
) -> CatalogRule {
    let source = match category {
        BhavaShubha => "Phaladeepika 6.44",
        _ => "Phaladeepika 6.57",
    };
    CatalogRule {
        id,
        name,
        category,
        source,
        description,
        house,
        eval,
    }
}

const ASHRAYA: &str = "BPHS 35.7; Saravali 21.18";
const DALA: &str = "BPHS 35.8; Saravali 21.18";
const SANKHYA: &str = "BPHS 35.16-17; Saravali 21.19";
const FLANKS: &str = "BPHS 37.7-10; Phaladeepika 6.5; Saravali 13.1";
const MOON_FROM_SUN: &str = "BPHS 37.1; Phaladeepika 6.14,6.18";
const SOLAR: &str = "BPHS 38.1; Saravali 14.1";
const KARTARI: &str = "BPHS 36.1-2; Phaladeepika 6.8";

pub(crate) static RULES: [CatalogRule; 138] = [
    rule("rajju", "Rajju Yoga", NabhasaAshraya, ASHRAYA,
        "All seven grahas in movable signs.", |f| f.ashraya(0)),
    rule("musala", "Musala Yoga", NabhasaAshraya, ASHRAYA,
        "All seven grahas in fixed signs.", |f| f.ashraya(1)),
    rule("nala", "Nala Yoga", NabhasaAshraya, ASHRAYA,
        "All seven grahas in dual signs.", |f| f.ashraya(2)),
    rule("mala", "Mala Yoga", NabhasaDala, DALA,
        "Benefics hold three kendras and no malefic is in a kendra.",
        |f| f.dala(&f.benefics, &f.malefics)),
    rule("sarpa", "Sarpa Yoga", NabhasaDala, DALA,
        "Malefics hold three kendras and no benefic is in a kendra.",
        |f| f.dala(&f.malefics, &f.benefics)),
    rule("gada", "Gada Yoga", NabhasaAkriti, "BPHS 35.9; Saravali 21.13",
        "All seven grahas in two successive kendras.",
        |f| f.pattern(&[houses(&[1, 4]), houses(&[4, 7]), houses(&[7, 10]), houses(&[1, 10])])),
    rule("sakata_nabhasa", "Nabhasa Sakata Yoga", NabhasaAkriti, "BPHS 35.9; Saravali 21.15",
        "All seven grahas in the 1st and 7th houses.", |f| f.pattern(&[houses(&[1, 7])])),
    rule("vihaga", "Vihaga Yoga", NabhasaAkriti, "BPHS 35.9; Saravali 21.15",
        "All seven grahas in the 4th and 10th houses.", |f| f.pattern(&[houses(&[4, 10])])),
    rule("shringataka", "Shringataka Yoga", NabhasaAkriti, "BPHS 35.10; Saravali 21.15",
        "The seven grahas fill the 1st, 5th and 9th houses.",
        |f| f.pattern(&[houses(&[1, 5, 9])])),
    rule("hala", "Hala Yoga", NabhasaAkriti, "BPHS 35.10; Saravali 21.15",
        "The seven grahas fill a trine of houses other than the lagna trine.",
        |f| f.pattern(&[houses(&[2, 6, 10]), houses(&[3, 7, 11]), houses(&[4, 8, 12])])),
    rule("vajra", "Vajra Yoga", NabhasaAkriti, "Saravali 21.14; BPHS 35.11",
        "Benefics in the 1st and 7th and malefics in the 4th and 10th.",
        |f| f.split(&[1, 7], &[4, 10])),
    rule("yava", "Yava Yoga", NabhasaAkriti, "Saravali 21.14; BPHS 35.11",
        "Benefics in the 4th and 10th and malefics in the 1st and 7th.",
        |f| f.split(&[4, 10], &[1, 7])),
    rule("kamala", "Kamala Yoga", NabhasaAkriti, "BPHS 35.12; Saravali 21.14",
        "The seven grahas fill the four kendras.", |f| f.pattern(&[houses(&KENDRAS)])),
    rule("vapi", "Vapi Yoga", NabhasaAkriti, "BPHS 35.12; Saravali 21.14",
        "The seven grahas fill the four panapharas or the four apoklimas.",
        |f| f.pattern(&[houses(&[2, 5, 8, 11]), houses(&[3, 6, 9, 12])])),
    rule("yupa", "Yupa Yoga", NabhasaAkriti, "BPHS 35.13; Saravali 21.12",
        "The seven grahas fill houses 1 to 4.", |f| f.pattern(&[run(1, 4)])),
    rule("shara", "Shara Yoga", NabhasaAkriti, "BPHS 35.13; Saravali 21.12",
        "The seven grahas fill houses 4 to 7.", |f| f.pattern(&[run(4, 4)])),
    rule("shakti", "Shakti Yoga", NabhasaAkriti, "BPHS 35.13; Saravali 21.12",
        "The seven grahas fill houses 7 to 10.", |f| f.pattern(&[run(7, 4)])),
    rule("danda", "Danda Yoga", NabhasaAkriti, "BPHS 35.13; Saravali 21.12",
        "The seven grahas fill houses 10 to 1.", |f| f.pattern(&[run(10, 4)])),
    rule("nauka", "Nauka Yoga", NabhasaAkriti, "BPHS 35.14; Saravali 21.11",
        "The seven grahas fill houses 1 to 7.", |f| f.pattern(&[run(1, 7)])),
    rule("koota", "Koota Yoga", NabhasaAkriti, "BPHS 35.14; Saravali 21.11",
        "The seven grahas fill houses 4 to 10.", |f| f.pattern(&[run(4, 7)])),
    rule("chatra", "Chatra Yoga", NabhasaAkriti, "BPHS 35.14; Saravali 21.11",
        "The seven grahas fill houses 7 to 1.", |f| f.pattern(&[run(7, 7)])),
    rule("chapa", "Chapa Yoga", NabhasaAkriti, "BPHS 35.14; Saravali 21.11",
        "The seven grahas fill houses 10 to 4.", |f| f.pattern(&[run(10, 7)])),
    rule("ardha_chandra", "Ardha Chandra Yoga", NabhasaAkriti, "Saravali 21.13 (quoted in BPHS 35)",
        "The seven grahas fill seven successive houses starting outside a kendra.",
        |f| f.pattern(&[2, 3, 5, 6, 8, 9, 11, 12].map(|first| run(first, 7)))),
    rule("chakra", "Chakra Yoga", NabhasaAkriti, "BPHS 35.15; Saravali 21.16",
        "The seven grahas fill the six odd houses.",
        |f| f.pattern(&[houses(&[1, 3, 5, 7, 9, 11])])),
    rule("samudra", "Samudra Yoga", NabhasaAkriti, "BPHS 35.15; Saravali 21.16",
        "The seven grahas fill the six even houses.",
        |f| f.pattern(&[houses(&[2, 4, 6, 8, 10, 12])])),
    rule("gola", "Gola Yoga", NabhasaSankhya, SANKHYA,
        "The seven grahas occupy one sign.", |f| f.sankhya(1)),
    rule("yuga", "Yuga Yoga", NabhasaSankhya, SANKHYA,
        "The seven grahas occupy two signs.", |f| f.sankhya(2)),
    rule("shoola", "Shoola Yoga", NabhasaSankhya, SANKHYA,
        "The seven grahas occupy three signs.", |f| f.sankhya(3)),
    rule("kedara", "Kedara Yoga", NabhasaSankhya, SANKHYA,
        "The seven grahas occupy four signs.", |f| f.sankhya(4)),
    rule("pasha", "Pasha Yoga", NabhasaSankhya, SANKHYA,
        "The seven grahas occupy five signs.", |f| f.sankhya(5)),
    rule("dama", "Daama Yoga", NabhasaSankhya, SANKHYA,
        "The seven grahas occupy six signs.", |f| f.sankhya(6)),
    rule("veena", "Veena Yoga", NabhasaSankhya, SANKHYA,
        "The seven grahas occupy seven signs.", |f| f.sankhya(7)),
    rule("sunapha", "Sunapha Yoga", Lunar, FLANKS,
        "Grahas other than the Sun in the 2nd from the Moon and none in the 12th.",
        |f| f.one_flank(Mo, 2)),
    rule("anapha", "Anapha Yoga", Lunar, FLANKS,
        "Grahas other than the Sun in the 12th from the Moon and none in the 2nd.",
        |f| f.one_flank(Mo, 12)),
    rule("durudhara", "Durudhara Yoga", Lunar, FLANKS,
        "Grahas other than the Sun on both sides of the Moon.", |f| f.both_flanks(Mo)),
    rule("kemadruma", "Kemadruma Yoga", Lunar, "BPHS 37.11-13",
        "No graha other than the Sun with or beside the Moon, nor in a kendra from the lagna.",
        |f| when(
            f.from(Mo, &X, &[1, 2, 12]).is_empty() && f.occupants(&X, &KENDRAS).is_empty(),
            &[Mo],
        )),
    rule("adhi_moon", "Chandra Adhi Yoga", Lunar, "BPHS 37.5; Phaladeepika 6.42",
        "Mercury, Jupiter or Venus in the 6th, 7th or 8th from the Moon.",
        |f| f.any_from_moon(&[6, 7, 8])),
    rule("dhana_moon", "Chandra Dhana Yoga", Lunar, "BPHS 37.6",
        "Mercury, Jupiter or Venus in an upachaya from the Moon.",
        |f| f.any_from_moon(&UPACHAYAS)),
    rule("adhama", "Adhama Yoga", Lunar, MOON_FROM_SUN,
        "The Moon in a kendra from the Sun.", |f| f.moon_from_sun(&KENDRAS)),
    rule("sama", "Sama Yoga", Lunar, MOON_FROM_SUN,
        "The Moon in a panaphara from the Sun.", |f| f.moon_from_sun(&[2, 5, 8, 11])),
    rule("varishtha", "Varishtha Yoga", Lunar, MOON_FROM_SUN,
        "The Moon in an apoklima from the Sun.", |f| f.moon_from_sun(&[3, 6, 9, 12])),
    rule("chandra_mangala", "Chandra Mangala Yoga", Lunar, "Saravali ch.15 (Moon-Mars)",
        "The Moon joined with Mars.", |f| when(f.conj(Mo, Ma), &[Mo, Ma])),
    rule("vesi", "Vesi Yoga", Solar, SOLAR,
        "Grahas other than the Moon in the 2nd from the Sun and none in the 12th.",
        |f| f.one_flank(Su, 2)),
    rule("vosi", "Vosi Yoga", Solar, SOLAR,
        "Grahas other than the Moon in the 12th from the Sun and none in the 2nd.",
        |f| f.one_flank(Su, 12)),
    rule("ubhayachari", "Ubhayachari Yoga", Solar, SOLAR,
        "Grahas other than the Moon on both sides of the Sun.", |f| f.both_flanks(Su)),
    rule("shubha_lagna", "Shubha Lagna Yoga", Lagna, "BPHS 36.1",
        "Benefics in the lagna and no malefic there.",
        |f| f.hemmed(&f.benefics, &f.malefics_and_nodes, &[1])),
    rule("ashubha_lagna", "Ashubha Lagna Yoga", Lagna, "BPHS 36.1",
        "Malefics in the lagna and no benefic there.",
        |f| f.hemmed(&f.malefics_and_nodes, &f.benefics, &[1])),
    rule("shubha_kartari", "Shubha Kartari Yoga", Lagna, KARTARI,
        "Benefics, and no malefic, on both sides of the lagna.",
        |f| f.hemmed(&f.benefics, &f.malefics_and_nodes, &[2, 12])),
    rule("papa_kartari", "Papa Kartari Yoga", Lagna, KARTARI,
        "Malefics, and no benefic, on both sides of the lagna.",
        |f| f.hemmed(&f.malefics_and_nodes, &f.benefics, &[2, 12])),
    rule("susubha", "Susubha Yoga", Lagna, "Phaladeepika 6.8",
        "Benefics in the 2nd with no malefic in or aspecting it.",
        |f| {
            let benefics = f.occupants(&f.benefics, &[2]);
            (!benefics.is_empty() && f.influencing(&f.malefics_and_nodes, 2).is_empty())
                .then_some(benefics)
        }),
    rule("lagnadhi", "Lagnadhi Yoga", Lagna, "BPHS 36.37",
        "Benefics in the 7th or 8th, free of malefic occupation and aspect.", |f| f.lagnadhi()),
    rule("kesari", "Gaja Kesari Yoga", Named, "Phaladeepika 6.14-16",
        "Jupiter in a kendra from the Moon.", |f| when(f.mk(Mo, Ju), &[Mo, Ju])),
    rule("gaja_kesari", "Gaja Kesari Yoga (BPHS)", Named, "BPHS 36.3-4",
        "Jupiter in an angle from the lagna or Moon, with a benefic, and unafflicted.",
        |f| f.gaja_kesari()),
    rule("amala", "Amala Yoga", Named, "BPHS 36.5-6; Phaladeepika 6.19",
        "Only benefics in the 10th from the lagna or the Moon.", |f| f.amala()),
    rule("parvata_bphs", "Parvata Yoga (BPHS)", Named, "BPHS 36.7-8",
        "A benefic in a kendra and no malefic in the 1st, 4th, 7th, 8th or 10th.",
        |f| {
            let benefics = f.occupants(&f.benefics, &KENDRAS);
            (!benefics.is_empty()
                && f.occupants(&f.malefics_and_nodes, &[1, 4, 7, 8, 10]).is_empty())
            .then_some(benefics)
        }),
    rule("parvata_phal", "Parvata Yoga (Phaladeepika)", Named, "Phaladeepika 6.35",
        "The lagna lord's dispositor own or exalted in a kendra or trikona.",
        |f| f.powerful_in_angle(f.dispositor_chain()[0])),
    rule("kahala_bphs", "Kahala Yoga (BPHS)", Named, "BPHS 36.9-10",
        "The 4th lord and Jupiter in mutual kendras with a strong lagna lord, or a dignified 4th lord with the 10th lord.",
        |f| f.kahala_bphs()),
    rule("kahala_phal", "Kahala Yoga (Phaladeepika)", Named, "Phaladeepika 6.35",
        "The second dispositor of the lagna lord own or exalted in a kendra or trikona.",
        |f| f.powerful_in_angle(f.dispositor_chain()[1])),
    rule("chamara_bphs", "Chamara Yoga (BPHS)", Named, "BPHS 36.11-12",
        "An exalted lagna lord in a kendra aspected by Jupiter, or two benefics in the 1st, 7th, 9th or 10th.",
        |f| f.chamara_bphs()),
    rule("shankha_bphs", "Shankha Yoga", Named, "BPHS 36.13-14",
        "The 5th and 6th lords in mutual kendras with a strong lagna lord, or the 1st and 10th lords joined in a movable sign with a strong 9th lord.",
        |f| f.shankha_bphs()),
    rule("bheri", "Bheri Yoga", Named, "BPHS 36.15-16",
        "Houses 1, 2, 7 and 12 occupied, or Venus, Jupiter and the lagna lord in kendras, with a strong 9th lord.",
        |f| f.bheri()),
    rule("mridanga", "Mridanga Yoga", Named, "BPHS 36.17",
        "A strong lagna lord with every other graha in a kendra or trikona, own or exalted.",
        |f| f.mridanga()),
    rule("shrinatha_bphs", "Shrinatha Yoga (BPHS)", Named, "BPHS 36.18",
        "The 7th lord in the 10th and an exalted 10th lord joined with the 9th lord.",
        |f| {
            let (seventh, ninth, tenth) = (f.l(7), f.l(9), f.l(10));
            when(
                f.h(seventh) == 10 && f.exalted(tenth) && f.conj(tenth, ninth),
                &[seventh, tenth, ninth],
            )
        }),
    rule("sharada", "Sharada Yoga", Named, "BPHS 36.19-20",
        "The 10th lord in the 5th with Mercury angular and the Sun in Leo, or a trine benefic from the Moon with Mars in the 11th.",
        |f| f.sharada()),
    rule("matsya", "Matsya Yoga", Named, "BPHS 36.21-22",
        "Benefics in the 1st and 9th, both kinds in the 5th and malefics in the 4th and 8th.",
        |f| f.matsya()),
    rule("kurma", "Kurma Yoga", Named, "BPHS 36.23-24",
        "Dignified benefics in the 5th to 7th and powerful malefics in the 3rd, 11th and 1st.",
        |f| f.kurma()),
    rule("khadga", "Khadga Yoga", Named, "BPHS 36.25-26",
        "The 2nd and 9th lords exchange and the lagna lord is in a kendra or trikona.",
        |f| {
            let (second, ninth, first) = (f.l(2), f.l(9), f.l(1));
            when(
                f.exchange(second, ninth) && f.in_house(first, &KENDRAS_AND_TRIKONAS),
                &[second, ninth, first],
            )
        }),
    rule("lakshmi_bphs", "Lakshmi Yoga (BPHS)", Named, "BPHS 36.27-28",
        "The 9th lord dignified in a kendra and the lagna lord strong.",
        |f| {
            let (ninth, first) = (f.l(9), f.l(1));
            when(
                f.in_house(ninth, &KENDRAS)
                    && (f.mt(ninth) || f.own_or_exalted(ninth))
                    && f.strong(first),
                &[ninth, first],
            )
        }),
    rule("lakshmi_phal", "Lakshmi Yoga (Phaladeepika)", Named, "Phaladeepika 6.21",
        "The 9th lord and Venus each own or exalted in a kendra or trikona.",
        |f| {
            let ninth = f.l(9);
            (f.powerful_in_angle(ninth).is_some() && f.powerful_in_angle(Ve).is_some())
                .then(|| vec![ninth, Ve])
        }),
    rule("kusuma", "Kusuma Yoga", Named, "BPHS 36.29-30",
        "A fixed lagna with Venus angular, the Moon in a trine with a benefic and Saturn in the 10th.",
        |f| f.kusuma()),
    rule("kalanidhi", "Kalanidhi Yoga", Named, "BPHS 36.31-32",
        "Jupiter in the 2nd or 5th, joined or aspected by Mercury and Venus.",
        |f| when(
            f.in_house(Ju, &[2, 5]) && f.ja(Ju, Me) && f.ja(Ju, Ve),
            &[Ju, Me, Ve],
        )),
    rule("kalpadruma", "Kalpadruma Yoga", Named, "BPHS 36.33-34",
        "The lagna lord and its dispositor chain all angular, trine or exalted.",
        |f| f.kalpadruma()),
    rule("hari", "Hari Yoga", Named, "BPHS 36.35",
        "Benefics in the 2nd, 12th and 8th from the 2nd lord.",
        |f| f.around(f.l(2), &[2, 12, 8])),
    rule("hara", "Hara Yoga", Named, "BPHS 36.35",
        "Benefics in the 4th, 9th and 8th from the 7th lord.",
        |f| f.around(f.l(7), &[4, 9, 8])),
    rule("brahma", "Brahma Yoga", Named, "BPHS 36.36",
        "Benefics in the 4th, 10th and 11th from the lagna lord.",
        |f| f.around(f.l(1), &[4, 10, 11])),
    rule("vasumat", "Vasumathi Yoga", Named, "Phaladeepika 6.19",
        "Mercury, Jupiter and Venus all in upachayas from the lagna or the Moon.",
        |f| f.vasumat()),
    rule("pushkala", "Pushkala Yoga", Named, "Phaladeepika 6.19",
        "The Moon sign lord well placed with the lagna lord and a strong benefic aspecting the lagna.",
        |f| f.pushkala()),
    rule("subhamala", "Subhamala Yoga", Named, "Phaladeepika 6.21",
        "Mercury, Jupiter and Venus fill houses 5, 6 and 7.", |f| f.garland(&[5, 6, 7])),
    rule("asubhamala", "Asubhamala Yoga", Named, "Phaladeepika 6.21",
        "Mercury, Jupiter and Venus fill houses 6, 8 and 12.", |f| f.garland(&[6, 8, 12])),
    rule("gauri", "Gauri Yoga", Named, "Phaladeepika 6.21",
        "A dignified Moon in a kendra or trikona aspected by Jupiter.",
        |f| when(
            f.powerful_in_angle(Mo).is_some() && f.asp(Ju, f.sg(Mo)),
            &[Mo, Ju],
        )),
    rule("sarasvati", "Sarasvati Yoga", Named, "Phaladeepika 6.26",
        "Venus, Jupiter and Mercury in kendras, trikonas or the 2nd with Jupiter dignified.",
        |f| when(
            [Ve, Ju, Me].into_iter().all(|p| f.in_house(p, &[1, 2, 4, 5, 7, 9, 10]))
                && f.dignified(Ju)
                && !f.combust(Ju),
            &[Ve, Ju, Me],
        )),
    rule("srikantha", "Srikantha Yoga", Named, "Phaladeepika 6.28",
        "The lagna lord, Sun and Moon dignified in kendras or trikonas.",
        |f| f.three_dignified([f.l(1), Su, Mo])),
    rule("srinatha_phal", "Srinatha Yoga (Phaladeepika)", Named, "Phaladeepika 6.28",
        "Venus, the 9th lord and Mercury dignified in kendras or trikonas.",
        |f| f.three_dignified([Ve, f.l(9), Me])),
    rule("virinchi", "Virinchi Yoga", Named, "Phaladeepika 6.28",
        "Jupiter, the 5th lord and Saturn dignified in kendras or trikonas.",
        |f| f.three_dignified([Ju, f.l(5), Sa])),
    rule("mahabhagya", "Mahabhagya Yoga", Named, "Phaladeepika 6.14",
        "A day birth of a man with Sun, Moon and lagna in odd signs, or a night birth of a woman with all in even signs.",
        |f| f.mahabhagya()),
    rule("sakata", "Sakata Yoga", Named, "Phaladeepika 6.14,6.17",
        "The Moon in the 6th, 8th or 12th from Jupiter and not in a kendra from the lagna.",
        |f| when(
            [6, 8, 12].contains(&frm(f.sg(Ju), f.sg(Mo))) && !f.in_house(Mo, &KENDRAS),
            &[Ju, Mo],
        )),
    rule("kendra_dignity_raja", "Kendra Dignity Raja Yoga", Raja, "Phaladeepika 7.1",
        "Three or more grahas own or exalted in kendras.",
        |f| {
            let found = f.pick(&S7, |p| f.in_house(p, &KENDRAS) && f.own_or_exalted(p));
            (found.len() >= 3).then_some(found)
        }),
    rule("digbala_raja", "Digbala Raja Yoga", Raja, "Phaladeepika 7.4",
        "Two or more grahas with directional strength.",
        |f| {
            let digbala = [(Ju, 1), (Me, 1), (Su, 10), (Ma, 10), (Sa, 7), (Mo, 4), (Ve, 4)];
            let found: Vec<_> = digbala
                .into_iter()
                .filter(|&(p, house)| f.h(p) == house)
                .map(|(p, _)| p)
                .collect();
            (found.len() >= 2).then_some(found)
        }),
    rule("exalted_four_raja", "Exalted Four Raja Yoga", Raja, "BPHS 39.45",
        "Four or more grahas exalted or in moolatrikona signs.",
        |f| {
            let found = f.pick(&S7, |p| f.exalted(p) || f.mt(p));
            (found.len() >= 4).then_some(found)
        }),
    rule("exalted_six_raja", "Exalted Six Raja Yoga", Raja, "BPHS 39.46",
        "Six or more grahas exalted.",
        |f| {
            let found = f.pick(&S7, |p| f.exalted(p));
            (found.len() >= 6).then_some(found)
        }),
    rule("kendra_upachaya_raja", "Kendra Upachaya Raja Yoga", Raja, "BPHS 39.48",
        "All benefics in kendras and all malefics in the 3rd, 6th or 11th.",
        |f| when(
            !f.benefics.is_empty()
                && f.benefics.iter().all(|&p| f.in_house(p, &KENDRAS))
                && f.malefics.iter().all(|&p| f.in_house(p, &[3, 6, 11])),
            &S7,
        )),
    rule("mars_mercury_2_raja", "Mars-Mercury Raja Yoga", Raja, "Phaladeepika 7.24",
        "Mars and Mercury in the 2nd.", |f| f.placed(&[(Ma, 2), (Me, 2)])),
    rule("sun_venus_4_raja", "Sun-Venus Raja Yoga", Raja, "Phaladeepika 7.24",
        "The Sun and Venus in the 4th.", |f| f.placed(&[(Su, 4), (Ve, 4)])),
    rule("mars_saturn_jupiter_raja", "Mars-Saturn-Jupiter Raja Yoga", Raja, "Phaladeepika 7.24",
        "Mars in the 10th, Saturn in the 11th and Jupiter in the lagna.",
        |f| f.placed(&[(Ma, 10), (Sa, 11), (Ju, 1)])),
    rule("dhana_venus_5", "Dhana Yoga (Venus in 5th)", Dhana, "BPHS 41.2",
        "Venus in its sign in the 5th with Mars in the 11th.",
        |f| f.fifth_wealth(&[2, 7], &[(Ve, 5), (Ma, 11)])),
    rule("dhana_mercury_5", "Dhana Yoga (Mercury in 5th)", Dhana, "BPHS 41.3",
        "Mercury in its sign in the 5th with the Moon, Mars and Jupiter in the 11th.",
        |f| f.fifth_wealth(&[3, 6], &[(Me, 5), (Mo, 11), (Ma, 11), (Ju, 11)])),
    rule("dhana_sun_5", "Dhana Yoga (Sun in 5th)", Dhana, "BPHS 41.4",
        "The Sun in Leo in the 5th with Saturn, the Moon and Jupiter in the 11th.",
        |f| f.fifth_wealth(&[5], &[(Su, 5), (Sa, 11), (Mo, 11), (Ju, 11)])),
    rule("dhana_saturn_5", "Dhana Yoga (Saturn in 5th)", Dhana, "BPHS 41.5",
        "Saturn in its sign in the 5th with the Sun and Moon in the 11th.",
        |f| f.fifth_wealth(&[10, 11], &[(Sa, 5), (Su, 11), (Mo, 11)])),
    rule("dhana_jupiter_5", "Dhana Yoga (Jupiter in 5th)", Dhana, "BPHS 41.6",
        "Jupiter in its sign in the 5th with Mercury in the 11th.",
        |f| f.fifth_wealth(&[9, 12], &[(Ju, 5), (Me, 11)])),
    rule("dhana_mars_5", "Dhana Yoga (Mars in 5th)", Dhana, "BPHS 41.7",
        "Mars in its sign in the 5th with Venus in the 11th.",
        |f| f.fifth_wealth(&[1, 8], &[(Ma, 5), (Ve, 11)])),
    rule("dhana_moon_5", "Dhana Yoga (Moon in 5th)", Dhana, "BPHS 41.8",
        "The Moon in Cancer in the 5th with Saturn in the 11th.",
        |f| f.fifth_wealth(&[4], &[(Mo, 5), (Sa, 11)])),
    rule("dhana_sun_lagna", "Dhana Yoga (Sun in Lagna)", Dhana, "BPHS 41.9",
        "The Sun in a Leo lagna, joined or aspected by Mars and Jupiter.",
        |f| f.lagna_wealth(f.lagna == 5, Su, &[Ma, Ju])),
    rule("dhana_moon_lagna", "Dhana Yoga (Moon in Lagna)", Dhana, "BPHS 41.10",
        "The Moon in a Cancer lagna, joined or aspected by Mercury and Jupiter.",
        |f| f.lagna_wealth(f.lagna == 4, Mo, &[Me, Ju])),
    rule("dhana_mars_lagna", "Dhana Yoga (Mars in Lagna)", Dhana, "BPHS 41.11",
        "Mars in its own sign in the lagna, joined or aspected by Mercury, Venus and Saturn.",
        |f| f.lagna_wealth(f.own(Ma), Ma, &[Me, Ve, Sa])),
    rule("dhana_mercury_lagna", "Dhana Yoga (Mercury in Lagna)", Dhana, "BPHS 41.12",
        "Mercury in its own sign in the lagna, joined or aspected by Saturn and Jupiter.",
        |f| f.lagna_wealth(f.own(Me), Me, &[Sa, Ju])),
    rule("dhana_jupiter_lagna", "Dhana Yoga (Jupiter in Lagna)", Dhana, "BPHS 41.13",
        "Jupiter in its own sign in the lagna, joined or aspected by Mercury and Mars.",
        |f| f.lagna_wealth(f.own(Ju), Ju, &[Me, Ma])),
    rule("dhana_venus_lagna", "Dhana Yoga (Venus in Lagna)", Dhana, "BPHS 41.14",
        "Venus in its own sign in the lagna, joined or aspected by Saturn and Mercury.",
        |f| f.lagna_wealth(f.own(Ve), Ve, &[Sa, Me])),
    rule("dhana_saturn_lagna", "Dhana Yoga (Saturn in Lagna)", Dhana, "BPHS 41.15",
        "Saturn in its own sign in the lagna, joined or aspected by Mars and Jupiter.",
        |f| f.lagna_wealth(f.own(Sa), Sa, &[Ma, Ju])),
    rule("daridra_lagna_vyaya", "Daridra Yoga (Lagna and 12th Lords)", Daridra, "BPHS 42.2",
        "The lagna and 12th lords exchange, the latter with a 2nd or 7th lord.",
        |f| f.penury_exchange(12, 12)),
    rule("daridra_lagna_ari", "Daridra Yoga (Lagna and 6th Lords)", Daridra, "BPHS 42.3",
        "The lagna and 6th lords exchange, the latter with a 2nd or 7th lord.",
        |f| f.penury_exchange(6, 6)),
    rule("daridra_ketu", "Daridra Yoga (Ketu)", Daridra, "BPHS 42.4",
        "The lagna lord in the 8th with Ketu in the lagna or with the Moon.",
        |f| {
            let first = f.l(1);
            let with_moon = f.sg(Ke) == f.sg(Mo);
            (f.h(first) == 8 && (f.h(Ke) == 1 || with_moon)).then(|| {
                let moon = if with_moon { vec![Mo] } else { Vec::new() };
                with(&[first, Ke], moon)
            })
        }),
    // BPHS 42.16 gives its own cancellation: Mercury's drishti turns it into wealth.
    rule("daridra_mars_saturn", "Daridra Yoga (Mars and Saturn in 2nd)", Daridra, "BPHS 42.16",
        "Mars and Saturn in the 2nd without Mercury's aspect.",
        |f| (!f.asp(Me, f.sg(Sa))).then(|| f.placed(&[(Ma, 2), (Sa, 2)])).flatten()),
    rule("daridra_sun", "Daridra Yoga (Sun in 2nd)", Daridra, "BPHS 42.17",
        "The Sun in the 2nd aspected by Saturn.",
        |f| when(f.h(Su) == 2 && f.asp(Sa, f.sg(Su)), &[Su, Sa])),
    rule("daridra_saturn", "Daridra Yoga (Saturn in 2nd)", Daridra, "BPHS 42.18",
        "Saturn in the 2nd aspected by the Sun.",
        |f| when(f.h(Sa) == 2 && f.asp(Su, f.sg(Sa)), &[Sa, Su])),
    bhava("chamara", "Chamara Yoga", BhavaShubha, 1,
        "Benefic influence on the 1st and its lord well placed.", |f| f.bhava_shubha(1)),
    bhava("dhenu", "Dhenu Yoga", BhavaShubha, 2,
        "Benefic influence on the 2nd and its lord well placed.", |f| f.bhava_shubha(2)),
    bhava("saurya", "Saurya Yoga", BhavaShubha, 3,
        "Benefic influence on the 3rd and its lord well placed.", |f| f.bhava_shubha(3)),
    bhava("jaladhi", "Jaladhi Yoga", BhavaShubha, 4,
        "Benefic influence on the 4th and its lord well placed.", |f| f.bhava_shubha(4)),
    bhava("chhatra", "Chhatra Yoga", BhavaShubha, 5,
        "Benefic influence on the 5th and its lord well placed.", |f| f.bhava_shubha(5)),
    bhava("astra", "Astra Yoga", BhavaShubha, 6,
        "Benefic influence on the 6th and its lord well placed.", |f| f.bhava_shubha(6)),
    bhava("kama", "Kama Yoga", BhavaShubha, 7,
        "Benefic influence on the 7th and its lord well placed.", |f| f.bhava_shubha(7)),
    bhava("asura", "Asura Yoga", BhavaShubha, 8,
        "Benefic influence on the 8th and its lord well placed.", |f| f.bhava_shubha(8)),
    bhava("bhagya", "Bhagya Yoga", BhavaShubha, 9,
        "Benefic influence on the 9th and its lord well placed.", |f| f.bhava_shubha(9)),
    bhava("khyati", "Khyati Yoga", BhavaShubha, 10,
        "Benefic influence on the 10th and its lord well placed.", |f| f.bhava_shubha(10)),
    bhava("parijata", "Parijata Yoga", BhavaShubha, 11,
        "Benefic influence on the 11th and its lord well placed.", |f| f.bhava_shubha(11)),
    bhava("musala_bhava", "Musala Yoga (12th House)", BhavaShubha, 12,
        "Benefic influence on the 12th and its lord well placed.", |f| f.bhava_shubha(12)),
    bhava("ava", "Ava Yoga", BhavaAshubha, 1,
        "The 1st lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(1)),
    bhava("nisswa", "Nisswa Yoga", BhavaAshubha, 2,
        "The 2nd lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(2)),
    bhava("mriti", "Mriti Yoga", BhavaAshubha, 3,
        "The 3rd lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(3)),
    bhava("kuhu", "Kuhu Yoga", BhavaAshubha, 4,
        "The 4th lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(4)),
    bhava("pamara", "Pamara Yoga", BhavaAshubha, 5,
        "The 5th lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(5)),
    bhava("harsha", "Harsha Yoga", BhavaAshubha, 6,
        "The 6th lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(6)),
    bhava("dushkriti", "Dushkriti Yoga", BhavaAshubha, 7,
        "The 7th lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(7)),
    bhava("sarala", "Sarala Yoga", BhavaAshubha, 8,
        "The 8th lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(8)),
    bhava("nirbhagya", "Nirbhagya Yoga", BhavaAshubha, 9,
        "The 9th lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(9)),
    bhava("duryoga", "Duryoga", BhavaAshubha, 10,
        "The 10th lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(10)),
    bhava("daridra", "Daridra Yoga", BhavaAshubha, 11,
        "The 11th lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(11)),
    bhava("vimala", "Vimala Yoga", BhavaAshubha, 12,
        "The 12th lord in the 6th, 8th or 12th.", |f| f.bhava_ashubha(12)),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_table_has_unique_ids_and_the_listed_counts_per_category() {
        let ids: HashSet<_> = RULES.iter().map(|r| r.id).collect();
        assert_eq!(ids.len(), RULES.len());
        for (category, count) in [
            (NabhasaAshraya, 3),
            (NabhasaDala, 2),
            (NabhasaAkriti, 20),
            (NabhasaSankhya, 7),
            (Lunar, 10),
            (Solar, 3),
            (Lagna, 6),
            (Named, 35),
            (Raja, 8),
            (Dhana, 14),
            (Daridra, 6),
            (BhavaShubha, 12),
            (BhavaAshubha, 12),
        ] {
            let found = RULES.iter().filter(|r| r.category == category).count();
            assert_eq!(found, count, "{category:?}");
        }
    }

    #[test]
    fn house_sets_wrap_around_the_zodiac() {
        assert_eq!(run(10, 4), houses(&[10, 11, 12, 1]));
        assert_eq!(frm(12, 1), 2);
        assert_eq!(nth_sign(12, 2), 1);
    }
}
