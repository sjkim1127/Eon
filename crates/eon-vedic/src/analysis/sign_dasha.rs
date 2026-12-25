//! The years of a sign in the Jaimini sign dashas, with the Scorpio and
//! Aquarius co-lord rules (BPHS 46.158-167).

use crate::core::chart::{VedicChart, VedicPosition};
use crate::core::planets::VedicPlanet;
use crate::prediction::rasi_dashas::is_odd_footed_sign;

/// Count from the sign to its lord's sign, forward for odd-footed signs and
/// backward for even-footed ones; a lord in the sign itself gives 12.
fn count(rasi: u8, lord_rasi: u8) -> u32 {
    let (from, to) = if is_odd_footed_sign(rasi) {
        (rasi, lord_rasi)
    } else {
        (lord_rasi, rasi)
    };
    match (to + 12 - from) % 12 {
        0 => 12,
        distance => u32::from(distance),
    }
}

fn position(chart: &VedicChart, planet: VedicPlanet) -> Option<&VedicPosition> {
    chart.planets.iter().find(|p| p.planet == planet)
}

/// The lord that measures a Scorpio (Mars, Ketu) or Aquarius (Saturn, Rahu)
/// dasha, with its sign. `None` when both co-lords occupy the sign itself,
/// which gives a flat 12 years.
pub(crate) fn co_lord(
    chart: &VedicChart,
    rasi: u8,
    first: VedicPlanet,
    second: VedicPlanet,
) -> Option<(VedicPlanet, u8)> {
    let (Some(a), Some(b)) = (position(chart, first), position(chart, second)) else {
        // A partial chart: whichever co-lord it holds.
        return [first, second]
            .into_iter()
            .find_map(|planet| position(chart, planet).map(|p| (planet, p.rasi)));
    };
    let take_first = Some((first, a.rasi));
    let take_second = Some((second, b.rasi));

    // Exactly one in the sign: the other one counts.
    match (a.rasi == rasi, b.rasi == rasi) {
        (true, true) => return None,
        (true, false) => return take_second,
        (false, true) => return take_first,
        (false, false) => {}
    }

    let exalted = |planet: VedicPlanet, p: &VedicPosition| p.rasi == planet.exaltation_rasi();
    match (exalted(first, a), exalted(second, b)) {
        (true, false) => return take_first,
        (false, true) => return take_second,
        _ => {}
    }

    // Together elsewhere the sign is settled; the lord that may carry the
    // exaltation adjustment is then the further advanced one.
    if a.rasi != b.rasi {
        let occupants = |sign: u8| {
            chart
                .planets
                .iter()
                .filter(|p| p.rasi == sign && p.planet != VedicPlanet::Ascendant)
                .count()
        };
        // Occupancy, then modality (dual over fixed over movable), then years.
        let strength = |sign: u8| (occupants(sign), (sign - 1) % 3, count(rasi, sign));
        let (of_first, of_second) = (strength(a.rasi), strength(b.rasi));
        if of_first > of_second {
            return take_first;
        }
        if of_second > of_first {
            return take_second;
        }
    }

    // The nodes move backward, so their advance is measured from the sign's end.
    let advance = |p: &VedicPosition| {
        let degree = p.sidereal_deg.rem_euclid(30.0);
        if matches!(p.planet, VedicPlanet::Rahu | VedicPlanet::Ketu) {
            30.0 - degree
        } else {
            degree
        }
    };
    if advance(b) > advance(a) {
        take_second
    } else {
        take_first
    }
}

/// Years of the dasha of sign `rasi` (1..=12).
///
/// With `adjust_exalt_debil` an exalted lord adds a year and a debilitated one
/// takes a year off (BPHS 46.166), so the result ranges over 0..=13.
pub(crate) fn sign_dasha_years(chart: &VedicChart, rasi: u8, adjust_exalt_debil: bool) -> u32 {
    let lord = match rasi {
        8 => co_lord(chart, rasi, VedicPlanet::Mars, VedicPlanet::Ketu),
        11 => co_lord(chart, rasi, VedicPlanet::Saturn, VedicPlanet::Rahu),
        _ => {
            let lord = VedicPlanet::get_ruler_of(rasi);
            Some((lord, position(chart, lord).map_or(rasi, |p| p.rasi)))
        }
    };
    let Some((lord, lord_rasi)) = lord else {
        return 12;
    };
    let years = count(rasi, lord_rasi);
    if !adjust_exalt_debil {
        years
    } else if lord_rasi == lord.exaltation_rasi() {
        years + 1
    } else if lord_rasi == lord.debilitation_rasi() {
        years - 1
    } else {
        years
    }
}

/// Synthetic charts for the unit tests of the sign dashas.
#[cfg(test)]
pub(crate) mod test_charts {
    use crate::core::chart::{VedicChart, VedicPosition};
    use crate::core::planets::VedicPlanet;

    fn position(planet: VedicPlanet, longitude: f64) -> VedicPosition {
        let rasi = (longitude / 30.0).floor() as u8 + 1;
        VedicPosition {
            planet,
            tropical_deg: longitude,
            sidereal_deg: longitude,
            nakshatra: 1,
            pada: 1,
            rasi,
            house_index: rasi,
            speed: 1.0,
            is_retrograde: false,
            is_combust: false,
            declination: 0.0,
            hora_rasi: 1,
            drekkana_rasi: 1,
            chaturthamsha_rasi: 1,
            panchamsa_rasi: 1,
            saptamsa_rasi: 1,
            ashtamsa_rasi: 1,
            navamsa_rasi: 1,
            dasamsa_rasi: 1,
            shashtamsa_rasi: 1,
            rudramsa_rasi: 1,
            dwadasamsa_rasi: 1,
            shodashamsa_rasi: 1,
            vimsamsa_rasi: 1,
            chaturvimshamsa_rasi: 1,
            saptavimsamsa_rasi: 1,
            trimsamsa_rasi: 1,
            khavedamsa_rasi: 1,
            akshavedamsa_rasi: 1,
            shashtyamsa_rasi: 1,
            navanavamsa_rasi: 1,
            ashtottaramsa_rasi: 1,
            dwadasdwadasamsa_rasi: 1,
        }
    }

    /// Longitudes in the order Su, Mo, Ma, Me, Ju, Ve, Sa, Ra, Ke; Aries rising.
    fn chart(longitudes: [f64; 9]) -> VedicChart {
        VedicChart {
            ascendant: position(VedicPlanet::Ascendant, 15.0),
            planets: VedicPlanet::GRAHAS
                .into_iter()
                .zip(longitudes)
                .map(|(planet, longitude)| position(planet, longitude))
                .collect(),
            aspects: Vec::new(),
            sav: crate::analysis::ashtakavarga::Sarvashtakavarga { points: [0; 12] },
            bav: Vec::new(),
            house_cusps: Vec::new(),
            midheaven_deg: None,
            karakas: Vec::new(),
            arudha_padas: Vec::new(),
            special_lagnas: Vec::new(),
            bhava_strengths: Vec::new(),
            vimshopaka_scores: Vec::new(),
            avasthas: Vec::new(),
            shadbalas: Vec::new(),
            panchanga: Default::default(),
            analysis_report: None,
            ayanamsa: 24.0,
        }
    }

    /// Su Le10, Mo Cn15, Ma Sc5, Me Vi20, Ju Cn5, Ve Ta12, Sa Li25, Ra Aq8, Ke Le8.
    pub(crate) fn chart_a() -> VedicChart {
        chart([130.0, 105.0, 215.0, 170.0, 95.0, 42.0, 205.0, 308.0, 128.0])
    }

    /// Su Le10, Mo Sg15, Ma Ta5, Me Vi20, Ju Ge5, Ve Cn12, Sa Cp25, Ra Ge8, Ke Sg8.
    pub(crate) fn chart_b() -> VedicChart {
        chart([130.0, 255.0, 35.0, 170.0, 65.0, 102.0, 295.0, 68.0, 248.0])
    }

    /// Su Ar10, Mo Ta15, Ma Sc5, Me Ge20, Ju Cn5, Ve Le12, Sa Vi25, Ra Ta8, Ke Sc8.
    pub(crate) fn chart_d() -> VedicChart {
        chart([10.0, 45.0, 215.0, 80.0, 95.0, 132.0, 175.0, 38.0, 218.0])
    }
}
