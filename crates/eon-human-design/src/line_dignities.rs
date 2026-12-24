//! Exaltation and detriment planet of each of the 384 lines.
//!
//! Transcribed from gbevin/GatesOfHumanity (Apache-2.0, Copyright 2022-2026 Geert Bevin),
//! commit 89104d1a73ae346a9623fc6d6431fd95fbae5e9e, `models/Entities.java`. That project states
//! the assignments are those of The Complete Rave I'Ching by Ra Uru Hu; its license does not
//! cover rights in the book. See THIRD_PARTY_NOTICES.md.

const SU: &str = "Sun";
const EA: &str = "Earth";
const MO: &str = "Moon";
const ME: &str = "Mercury";
const VE: &str = "Venus";
const MA: &str = "Mars";
const JU: &str = "Jupiter";
const SA: &str = "Saturn";
const UR: &str = "Uranus";
const NE: &str = "Neptune";
const PL: &str = "Pluto";

/// `(exaltation planets, detriment planet)` of one line.
pub(crate) type LineDignity = (&'static [&'static str], Option<&'static str>);

/// Indexed `[gate - 1][line - 1]`.
#[rustfmt::skip]
pub(crate) const LINE_DIGNITIES: [[LineDignity; 6]; 64] = [
    /*  1 */ [(&[MO], Some(UR)), (&[VE], Some(MA)), (&[MA], Some(EA)), (&[EA], Some(JU)), (&[MA], Some(UR)), (&[EA], Some(PL))],
    /*  2 */ [(&[VE], Some(MA)), (&[SA], Some(MA)), (&[JU], Some(UR)), (&[VE], Some(MA)), (&[ME], Some(EA)), (&[ME], Some(SA))],
    /*  3 */ [(&[EA], Some(ME)), (&[MA], Some(UR)), (&[VE], Some(PL)), (&[NE], Some(MA)), (&[MA], Some(EA)), (&[SU], Some(PL))],
    /*  4 */ [(&[MO], Some(EA)), (&[MO], Some(MA)), (&[VE], Some(PL)), (&[SU], Some(SA)), (&[JU], Some(PL)), (&[ME], Some(MA))],
    /*  5 */ [(&[MA], Some(EA)), (&[VE], Some(PL)), (&[NE], Some(MO)), (&[UR], Some(SU)), (&[VE], Some(PL)), (&[NE], None)],
    /*  6 */ [(&[PL], Some(ME)), (&[VE], Some(MA)), (&[NE], Some(PL)), (&[SU], Some(PL)), (&[VE], Some(MO)), (&[ME], Some(VE))],
    /*  7 */ [(&[VE], Some(ME)), (&[NE], Some(ME)), (&[MO], Some(ME)), (&[SU], Some(UR)), (&[VE], Some(NE)), (&[ME], Some(UR))],
    /*  8 */ [(&[NE], Some(ME)), (&[SU], Some(EA)), (&[MO], Some(SA)), (&[JU], Some(ME)), (&[JU], Some(SU)), (&[VE], Some(PL))],
    /*  9 */ [(&[PL], Some(MA)), (&[PL], Some(JU)), (&[EA], Some(SU)), (&[MO], Some(MA)), (&[JU], Some(EA)), (&[MO], Some(PL))],
    /* 10 */ [(&[SU], Some(MO)), (&[ME], Some(MA)), (&[EA], Some(MO)), (&[UR], Some(ME)), (&[JU], Some(MA)), (&[PL], Some(SA))],
    /* 11 */ [(&[MO], Some(MA)), (&[NE], Some(MA)), (&[PL], Some(VE)), (&[MO, VE], Some(SU)), (&[MO], Some(ME)), (&[NE], Some(JU))],
    /* 12 */ [(&[VE], Some(JU)), (&[SA], Some(ME)), (&[NE], Some(MA)), (&[EA], Some(ME)), (&[SU], Some(MA)), (&[SU], Some(EA))],
    /* 13 */ [(&[VE], Some(MO)), (&[MO], Some(SU)), (&[EA], Some(VE)), (&[PL], Some(VE)), (&[NE], Some(JU)), (&[MA], Some(ME))],
    /* 14 */ [(&[JU], Some(ME)), (&[JU], Some(MA)), (&[EA], Some(NE)), (&[MO], Some(MA)), (&[SU], Some(VE)), (&[SU], Some(EA))],
    /* 15 */ [(&[VE], Some(MA)), (&[SU], Some(EA)), (&[EA], Some(ME)), (&[JU], Some(SA)), (&[JU], Some(PL)), (&[PL], Some(VE))],
    /* 16 */ [(&[EA], Some(ME)), (&[SU], Some(ME)), (&[MO], Some(MA)), (&[JU], Some(MA)), (&[PL], Some(MO)), (&[NE], Some(JU))],
    /* 17 */ [(&[MA], Some(VE)), (&[SU], Some(MO)), (&[PL], Some(EA)), (&[PL], Some(JU)), (&[UR], Some(MA)), (&[MO], Some(JU))],
    /* 18 */ [(&[EA], Some(JU)), (&[PL], Some(MO)), (&[NE], Some(JU)), (&[EA], Some(ME)), (&[SA], Some(UR)), (&[MA], Some(MO))],
    /* 19 */ [(&[SU], Some(MO)), (&[JU], Some(ME)), (&[VE], Some(MO)), (&[MA], Some(VE)), (&[EA], Some(JU)), (&[JU], Some(MA))],
    /* 20 */ [(&[VE], Some(MO)), (&[VE], Some(MO)), (&[SU], Some(EA)), (&[JU], Some(ME)), (&[SA], Some(UR)), (&[VE], Some(ME))],
    /* 21 */ [(&[MA], Some(MO)), (&[MA], Some(NE)), (&[NE], Some(JU)), (&[JU], Some(EA)), (&[JU], Some(PL)), (&[PL], Some(VE))],
    /* 22 */ [(&[MO], Some(MA)), (&[SU], Some(JU)), (&[SA], Some(MA)), (&[NE], Some(MA)), (&[JU], Some(MA)), (&[SU], Some(MA))],
    /* 23 */ [(&[JU], Some(MA)), (&[JU], Some(MO)), (&[SU], Some(PL)), (&[SU], Some(EA)), (&[JU], Some(MO)), (&[MA], Some(JU))],
    /* 24 */ [(&[SU], Some(NE)), (&[MO], Some(MA)), (&[VE], Some(JU)), (&[SA], Some(NE)), (&[MO], Some(MA)), (&[JU], Some(PL))],
    /* 25 */ [(&[NE], Some(ME)), (&[ME], Some(MA)), (&[MA], Some(PL)), (&[VE, JU], None), (&[VE], Some(JU)), (&[EA], Some(UR))],
    /* 26 */ [(&[NE], Some(MA)), (&[SU], Some(PL)), (&[SU], Some(SA)), (&[PL], Some(SA)), (&[MA], Some(VE)), (&[SU], Some(MO))],
    /* 27 */ [(&[SU], Some(EA)), (&[MO], Some(MA)), (&[PL], Some(MA)), (&[JU], Some(MA)), (&[JU], Some(SA)), (&[MO], Some(PL))],
    /* 28 */ [(&[MA], Some(VE)), (&[SU], Some(JU)), (&[SA], Some(JU)), (&[JU], Some(ME)), (&[PL], Some(SU)), (&[PL], Some(NE))],
    /* 29 */ [(&[MA], Some(NE)), (&[SU], Some(VE)), (&[MA], Some(JU)), (&[SA], Some(VE)), (&[SU], Some(EA)), (&[MA], Some(JU))],
    /* 30 */ [(&[SU], Some(JU)), (&[SU], Some(MA)), (&[PL], Some(JU)), (&[PL], Some(JU)), (&[JU], Some(PL)), (&[MA], Some(MO))],
    /* 31 */ [(&[SU], Some(EA)), (&[JU], Some(ME)), (&[SU], Some(JU)), (&[MO], Some(MA)), (&[PL], Some(MO)), (&[SU], Some(MO))],
    /* 32 */ [(&[SU], Some(MA)), (&[VE], Some(JU)), (&[ME], Some(JU)), (&[JU], Some(SA)), (&[MO], Some(MA)), (&[PL], Some(NE))],
    /* 33 */ [(&[SU], Some(MA)), (&[JU], Some(NE)), (&[JU], Some(MA)), (&[PL], Some(NE)), (&[PL], Some(JU)), (&[SU], Some(JU))],
    /* 34 */ [(&[SA], Some(PL)), (&[MA], Some(VE)), (&[SA], Some(ME)), (&[PL], Some(MA)), (&[MA], Some(MO)), (&[EA], Some(JU))],
    /* 35 */ [(&[VE], Some(NE)), (&[VE], Some(MO)), (&[JU], Some(SU)), (&[MO], Some(MA)), (&[ME], Some(JU)), (&[SA], Some(MA))],
    /* 36 */ [(&[MA], Some(JU)), (&[NE], Some(MO)), (&[PL], Some(JU)), (&[PL], Some(MO)), (&[PL], Some(ME)), (&[JU], Some(SA))],
    /* 37 */ [(&[VE], None), (&[JU], Some(ME)), (&[JU], Some(MA)), (&[MO], Some(SA)), (&[VE], Some(MA)), (&[VE], Some(ME))],
    /* 38 */ [(&[NE], Some(MA)), (&[PL], Some(MO)), (&[SU], Some(EA)), (&[PL], Some(MA)), (&[SA], Some(PL)), (&[SA], Some(EA))],
    /* 39 */ [(&[MA], Some(ME)), (&[MO], Some(JU)), (&[JU], Some(EA)), (&[MO], Some(SU)), (&[NE], Some(MA)), (&[MO], Some(MA))],
    /* 40 */ [(&[SU], Some(MO)), (&[SU], Some(MO)), (&[PL], Some(MA)), (&[UR], Some(MA)), (&[UR], Some(EA)), (&[SU], Some(EA))],
    /* 41 */ [(&[NE], Some(ME)), (&[SA], Some(MA)), (&[SA], Some(MO)), (&[EA], Some(VE)), (&[MA], Some(VE)), (&[SA], Some(PL))],
    /* 42 */ [(&[SU], Some(VE)), (&[SU], Some(VE)), (&[MA], Some(MO)), (&[MO], Some(VE)), (&[SU], Some(VE)), (&[MO], Some(SA))],
    /* 43 */ [(&[PL], Some(VE)), (&[PL], Some(MO)), (&[PL], Some(MO)), (&[ME], Some(JU)), (&[MO], Some(VE)), (&[SU], Some(MA))],
    /* 44 */ [(&[PL], Some(VE)), (&[JU], Some(MA)), (&[MA], Some(NE)), (&[PL], Some(SU)), (&[UR], Some(MA)), (&[PL], Some(EA))],
    /* 45 */ [(&[JU], Some(MA)), (&[UR], Some(MA)), (&[NE], Some(MA)), (&[JU], Some(MA)), (&[UR], Some(JU)), (&[UR], Some(JU))],
    /* 46 */ [(&[NE], Some(JU)), (&[SU], Some(MA)), (&[MO], Some(MA)), (&[EA], Some(PL)), (&[MO], Some(NE)), (&[SA], Some(NE))],
    /* 47 */ [(&[SA], Some(NE)), (&[SA], Some(ME)), (&[JU], Some(MA)), (&[SA], Some(MO)), (&[VE], None), (&[], Some(SU))],
    /* 48 */ [(&[MO], Some(MA)), (&[PL], Some(VE)), (&[MO], Some(ME)), (&[SU], Some(EA)), (&[MA], Some(MO)), (&[VE], Some(MO))],
    /* 49 */ [(&[JU], Some(SU)), (&[EA], Some(PL)), (&[NE], Some(PL)), (&[JU], Some(MA)), (&[MO], Some(MA)), (&[NE], Some(SA))],
    /* 50 */ [(&[MA], Some(VE)), (&[SU], Some(VE)), (&[MO], Some(ME)), (&[SA], Some(MA)), (&[SA], Some(MA)), (&[VE], Some(MO))],
    /* 51 */ [(&[PL], Some(VE)), (&[MA], Some(ME)), (&[SU], Some(JU)), (&[UR], Some(ME)), (&[SU], Some(MA)), (&[SU], Some(PL))],
    /* 52 */ [(&[EA], Some(MA)), (&[VE], Some(MA)), (&[SA], Some(VE)), (&[SA], Some(JU)), (&[EA], Some(PL)), (&[VE], Some(NE))],
    /* 53 */ [(&[NE], Some(VE)), (&[MO], Some(MA)), (&[MO], Some(MA)), (&[MO], Some(VE)), (&[NE], Some(EA)), (&[MO], Some(PL))],
    /* 54 */ [(&[PL], Some(VE)), (&[SA], Some(MA)), (&[PL], Some(VE)), (&[], None), (&[SU], None), (&[SA], Some(JU))],
    /* 55 */ [(&[JU], Some(VE)), (&[VE], Some(EA)), (&[SA], Some(MA)), (&[JU], Some(MA)), (&[UR], Some(SU)), (&[SA], Some(MO))],
    /* 56 */ [(&[MO], Some(MA)), (&[UR], Some(MO)), (&[SU], Some(VE)), (&[MO], Some(ME)), (&[UR], Some(MA)), (&[SU], Some(PL))],
    /* 57 */ [(&[VE], Some(MO)), (&[VE], Some(MO)), (&[ME], None), (&[VE], Some(MA)), (&[PL], Some(MO)), (&[UR], Some(MA))],
    /* 58 */ [(&[VE], Some(MO)), (&[], Some(UR)), (&[UR], Some(MA)), (&[PL], Some(NE)), (&[MO], Some(SU)), (&[MO], Some(ME))],
    /* 59 */ [(&[SU], Some(ME)), (&[UR], Some(PL)), (&[SA], Some(MA)), (&[VE], Some(ME)), (&[SU], Some(UR)), (&[VE], Some(ME))],
    /* 60 */ [(&[VE], Some(ME)), (&[SA], Some(EA)), (&[SA], Some(MA)), (&[ME], Some(VE)), (&[NE], Some(JU)), (&[UR], Some(ME))],
    /* 61 */ [(&[NE], Some(VE)), (&[MO], Some(MA)), (&[MO], Some(MA)), (&[SA], Some(JU)), (&[SA], Some(MA)), (&[PL], Some(MA))],
    /* 62 */ [(&[NE], Some(MA)), (&[SA], Some(ME)), (&[UR], Some(VE)), (&[VE], Some(PL)), (&[MO], Some(NE)), (&[SA], Some(ME))],
    /* 63 */ [(&[SU], Some(MA)), (&[JU], Some(UR)), (&[JU], Some(SA)), (&[ME], Some(MA)), (&[SU], Some(MA)), (&[JU], Some(PL))],
    /* 64 */ [(&[VE], Some(MA)), (&[VE], Some(MO)), (&[SA], Some(MO)), (&[MO], Some(MA)), (&[VE], Some(JU)), (&[ME], Some(VE))],
];
