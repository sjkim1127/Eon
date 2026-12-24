use anyhow::Result;
use clap::{Parser, Subcommand};

mod commands;
mod format;

use commands::*;

#[derive(Parser, Debug)]
#[command(
    name = "eon",
    author = "SJKim <sjkim1127@github.com>",
    version,
    about = "Eon: The Destiny Reversing Intelligence Engine (Native CLI & AI Agent Interface)",
    long_about = "High-performance native CLI that analyzes destiny across 7 ancient & modern metaphysical systems:\n\
                  - Saju (Four Pillars of Destiny)\n\
                  - Vedic Astrology (Jyotish)\n\
                  - Western Astrology\n\
                  - Zi Wei Dou Shu (Purple Star Astrology)\n\
                  - Human Design\n\
                  - QiMen DunJia\n\
                  - Pythagorean Numerology\n\n\
                  Built specifically for AI Agents, LLM Context Prompts, and Metaphysical Engineers."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Comprehensive 7-engine destiny analysis (Saju + Vedic + Western + ZWDS + HD + QiMen + Numerology)
    Analyze(analyze::AnalyzeCommand),

    /// Generate an optimized LLM system prompt / context block for AI Agents
    Prompt(prompt::PromptCommand),

    /// Daily almanac (黃曆): day officer, deities, mansion, 宜忌, hours
    Almanac(almanac::AlmanacCommand),

    /// Date selection (擇日): the dates of a range that meet almanac criteria
    SelectDates(select_dates::SelectDatesCommand),

    /// Saju (Four Pillars of Destiny) analysis
    Saju(saju::SajuCommand),

    /// Vedic Astrology (Jyotish) analysis
    Vedic(vedic::VedicCommand),

    /// Western Astrology (Big 3, Houses, Aspects) analysis
    Western(western::WesternCommand),

    /// Zi Wei Dou Shu (12 Palaces, Stars, Patterns) analysis
    Zwds(zwds::ZwdsCommand),

    /// Human Design (Type, Authority, Centers, Channels) analysis
    Hd(hd::HdCommand),

    /// QiMen DunJia (9 Palaces, 8 Doors, 9 Stars, 8 Deities) analysis
    Qimen(qimen::QimenCommand),

    /// Da Liu Ren (大六壬) board: plates, four lessons and three transmissions
    Liuren(liuren::LiurenCommand),

    /// I Ching / HeLuo Destiny Hexagrams (Pre-natal, Post-natal, Lifetime Cycles) analysis
    Iching(iching::IchingCommand),

    /// Pythagorean Numerology (5 Core Numbers, Pinnacles, Personal Year) analysis
    Numerology(numerology::NumerologyCommand),

    /// Two-person compatibility: Saju, Vedic (Ashtakoota), Western (synastry/composite), Human Design
    Compat(compat::CompatCommand),

    /// Saju luck cycles (major, yearly, monthly, daily, hourly) at a given moment
    Transit(transit::TransitCommand),

    /// Human Design Penta for a group of 3 to 5 people
    Penta(penta::PentaCommand),

    /// Sun and Moon rise, set, meridian transit and twilight of one local day
    RiseSet(rise_set::RiseSetCommand),

    /// Panchanga and muhurta windows of one day at a place
    Panchanga(panchanga::PanchangaCommand),

    /// Run Model Context Protocol (MCP) stdio server for Claude, Cursor, and AI Agents
    Mcp(mcp::McpCommand),

    /// I Ching casting: lines, coins, seed, 梅花易數 numbers or time, and 六爻
    Cast(cast::CastCommand),

    /// Look up one of the 64 hexagrams with its texts
    Hexagram(hexagram::HexagramCommand),
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze(cmd) => analyze::run(cmd),
        Commands::Prompt(cmd) => prompt::run(cmd),
        Commands::Almanac(cmd) => almanac::run(cmd),
        Commands::SelectDates(cmd) => select_dates::run(cmd),
        Commands::Saju(cmd) => saju::run(cmd),
        Commands::Vedic(cmd) => vedic::run(cmd),
        Commands::Western(cmd) => western::run(cmd),
        Commands::Zwds(cmd) => zwds::run(cmd),
        Commands::Hd(cmd) => hd::run(cmd),
        Commands::Qimen(cmd) => qimen::run(cmd),
        Commands::Liuren(cmd) => liuren::run(cmd),
        Commands::Iching(cmd) => iching::run(cmd),
        Commands::Numerology(cmd) => numerology::run(cmd),
        Commands::Compat(cmd) => compat::run(cmd),
        Commands::Transit(cmd) => transit::run(cmd),
        Commands::Penta(cmd) => penta::run(cmd),
        Commands::RiseSet(cmd) => rise_set::run(cmd),
        Commands::Panchanga(cmd) => panchanga::run(cmd),
        Commands::Mcp(cmd) => mcp::run(cmd),
        Commands::Cast(cmd) => cast::run(cmd),
        Commands::Hexagram(cmd) => hexagram::run(cmd),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("eon").chain(args.iter().copied()))
    }

    #[test]
    fn negative_coordinates_are_accepted_without_equals_sign() {
        let cli = parse(&[
            "saju",
            "--birth",
            "1990-05-15 10:30",
            "--lat",
            "-33.87",
            "--lon",
            "-122.4",
        ])
        .expect("negative lat/lon must parse");
        match cli.command {
            Commands::Saju(cmd) => {
                assert_eq!(cmd.birth.lat, Some(-33.87));
                assert_eq!(cmd.birth.lon, Some(-122.4));
            }
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn single_engine_formats_list_only_what_they_do() {
        assert!(parse(&["saju", "--birth", "1990-05-15", "--format", "json"]).is_ok());
        assert!(parse(&["saju", "--birth", "1990-05-15", "--format", "text"]).is_ok());
        // Legacy spellings stay accepted as aliases of `text`.
        assert!(parse(&["saju", "--birth", "1990-05-15", "--format", "agent"]).is_ok());
        assert!(parse(&["saju", "--birth", "1990-05-15", "--format", "markdown"]).is_ok());
        assert!(parse(&["saju", "--birth", "1990-05-15", "--format", "bogus"]).is_err());
    }

    #[test]
    fn minor_luck_takes_the_two_rules() {
        for command in ["saju", "transit"] {
            for rule in ["hour", "fixed"] {
                let args = [command, "--birth", "1990-05-15", "--minor-luck", rule];
                assert!(parse(&args).is_ok(), "{args:?}");
            }
            assert!(parse(&[command, "--birth", "1990-05-15", "--minor-luck", "moon"]).is_err());
        }
    }

    #[test]
    fn almanac_and_select_dates_parse() {
        assert!(parse(&["almanac"]).is_ok());
        assert!(parse(&["almanac", "--date=-0500-06-15", "--hours"]).is_ok());
        assert!(parse(&["select-dates", "--from", "2026-12-01"]).is_err());
        let cli = parse(&[
            "select-dates",
            "--from",
            "2026-12-01",
            "--to",
            "2026-12-31",
            "--activity",
            "嫁娶",
            "--activity",
            "travel",
            "--yellow",
        ])
        .expect("select-dates must parse");
        match cli.command {
            Commands::SelectDates(cmd) => {
                assert_eq!(cmd.activities, ["嫁娶", "travel"]);
                assert_eq!((cmd.limit, cmd.tz.as_str()), (100, "Asia/Seoul"));
                assert!(cmd.yellow);
            }
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn analyze_text_is_an_alias_of_agent() {
        let agent = parse(&["analyze", "--birth", "1990-05-15", "--format", "agent"]).unwrap();
        let text = parse(&["analyze", "--birth", "1990-05-15", "--format", "text"]).unwrap();
        let fmt = |c: Cli| match c.command {
            Commands::Analyze(a) => a.format,
            other => panic!("unexpected command: {other:?}"),
        };
        assert_eq!(fmt(agent), fmt(text));
    }

    #[test]
    fn two_person_and_group_commands_parse() {
        let cli = parse(&[
            "compat",
            "--birth",
            "2004-11-27 22:00",
            "--partner-birth",
            "1999-03-08 14:20",
            "--partner-lat",
            "-33.87",
            "--system",
            "vedic",
        ])
        .expect("compat must parse");
        match cli.command {
            Commands::Compat(cmd) => {
                assert_eq!(cmd.partner.birth, "1999-03-08 14:20");
                assert_eq!(cmd.partner.lat, Some(-33.87));
                assert_eq!(cmd.partner.gender, "f");
                assert_eq!(cmd.system, compat::CompatSystem::Vedic);
            }
            other => panic!("unexpected command: {other:?}"),
        }
        // The partner's birth is mandatory.
        assert!(parse(&["compat", "--birth", "2004-11-27 22:00"]).is_err());

        let penta = parse(&[
            "penta",
            "--member",
            "1990-05-15 10:30",
            "--member",
            "1988-01-02 08:00@Busan",
        ])
        .expect("penta must parse");
        match penta.command {
            Commands::Penta(cmd) => assert_eq!(cmd.members.len(), 2),
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn rise_set_parses_negative_values_and_both_spellings_of_centre() {
        let cli = parse(&[
            "rise-set",
            "--date=-0500-06-15",
            "--lat",
            "-33.87",
            "--lon",
            "151.2",
            "--disc",
            "center",
        ])
        .expect("rise-set must parse");
        match cli.command {
            Commands::RiseSet(cmd) => {
                assert_eq!(cmd.date.as_deref(), Some("-0500-06-15"));
                assert_eq!(cmd.lat, Some(-33.87));
                assert_eq!(cmd.disc, rise_set::DiscArg::Centre);
                assert_eq!(cmd.horizon_height, 0.0);
            }
            other => panic!("unexpected command: {other:?}"),
        }
        // Every argument is optional.
        assert!(parse(&["rise-set"]).is_ok());
        assert!(parse(&["rise-set", "--disc", "centre", "--horizon-height", "1000"]).is_ok());
        assert!(parse(&["rise-set", "--disc", "limb"]).is_err());
    }

    #[test]
    fn calendar_flags_parse_for_both_people_and_julian_excludes_lunar() {
        let cli = parse(&[
            "compat",
            "--birth",
            "1642-12-25",
            "--julian",
            "--partner-birth",
            "2012-04-01",
            "--partner-lunar",
            "--partner-lunar-calendar",
            "chinese",
        ])
        .expect("compat must parse");
        match cli.command {
            Commands::Compat(cmd) => {
                assert!(cmd.birth.julian && !cmd.partner.julian);
                assert_eq!(cmd.birth.lunar_calendar, LunarCalendarArg::Korean);
                assert_eq!(cmd.partner.lunar_calendar, LunarCalendarArg::Chinese);
            }
            other => panic!("unexpected command: {other:?}"),
        }
        for args in [
            &["saju", "--birth", "1600-01-01", "--julian", "--lunar"][..],
            &[
                "compat",
                "--birth",
                "1990-01-01",
                "--partner-birth",
                "1600-01-01",
                "--partner-julian",
                "--partner-lunar",
            ],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }

        let help = parse(&["saju", "--help"]).unwrap_err().to_string();
        assert!(help.contains("1732-02-11"), "{help}");
        assert!(
            help.contains("not a reconstruction of historical dynastic calendars"),
            "{help}"
        );
    }

    #[test]
    fn panchanga_flags() {
        let cli = parse(&[
            "panchanga",
            "--date=-0500-06-15",
            "--lat",
            "-33.87",
            "--lon",
            "151.2",
            "--rise-convention",
            "hindu",
            "--janma-nakshatra",
            "27",
            "--janma-rasi",
            "12",
        ])
        .expect("panchanga must parse");
        match cli.command {
            Commands::Panchanga(cmd) => {
                assert_eq!(cmd.lat, Some(-33.87));
                assert_eq!(cmd.janma_nakshatra, Some(27));
                assert_eq!(cmd.rise_convention.as_deref(), Some("hindu"));
            }
            other => panic!("unexpected command: {other:?}"),
        }
        assert!(parse(&["panchanga"]).is_ok());
        assert!(parse(&[
            "panchanga",
            "--birth",
            "1990-05-15 10:30",
            "--birth-city",
            "Busan"
        ])
        .is_ok());
        for bad in [
            &[
                "panchanga",
                "--date",
                "2024-05-15",
                "--at",
                "2024-05-15 10:00",
            ][..],
            &["panchanga", "--birth", "1990-05-15", "--janma-rasi", "3"],
            &["panchanga", "--birth-city", "Busan"],
            &["panchanga", "--janma-nakshatra", "28"],
            &["panchanga", "--janma-rasi", "0"],
            &["panchanga", "--rise-convention", "noon"],
            &["panchanga", "--ayanamsa", "tropical"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn hd_overlay_flags_are_mutually_exclusive() {
        assert!(parse(&["hd", "--birth", "1990-05-15", "--transit-at", "2027-01-01"]).is_ok());
        assert!(parse(&["hd", "--birth", "1990-05-15", "--return", "saturn"]).is_ok());
        assert!(parse(&[
            "hd",
            "--birth",
            "1990-05-15",
            "--transit-at",
            "2027-01-01",
            "--return",
            "solar"
        ])
        .is_err());
        assert!(parse(&["hd", "--birth", "1990-05-15", "--return", "mars"]).is_err());
    }

    #[test]
    fn western_timing_techniques_are_mutually_exclusive() {
        for flag in [
            ["--transit-at", "2026-11-20"],
            ["--progress-to", "2026-11-20"],
            ["--solar-arc-to", "2026-11-20"],
            ["--profection-at", "2026-11-20"],
            ["--solar-return", "2027"],
            ["--lunar-return-after", "2026-11-20"],
        ] {
            assert!(parse(&["western", "--birth", "1990-05-15 10:30", flag[0], flag[1]]).is_ok());
        }
        assert!(parse(&[
            "western",
            "--birth",
            "1990-05-15 10:30",
            "--transit-at",
            "2026-11-20",
            "--solar-return",
            "2027"
        ])
        .is_err());
        assert!(parse(&["western", "--birth", "1990-05-15", "--solar-return", "soon"]).is_err());
    }

    #[test]
    fn qimen_accepts_the_scope_method_and_hidden_stem_options() {
        let base = ["qimen", "--birth", "2026-12-23 12:00"];
        for extra in [
            ["--scope", "day"],
            ["--scope", "month"],
            ["--scope", "year"],
            ["--ju-method", "zhirun"],
            ["--hidden-stems", "door"],
        ] {
            assert!(
                parse(&[&base[..], &extra[..]].concat()).is_ok(),
                "{extra:?}"
            );
        }
        for extra in [["--scope", "decade"], ["--ju-method", "maoshan"]] {
            assert!(
                parse(&[&base[..], &extra[..]].concat()).is_err(),
                "{extra:?}"
            );
        }
    }

    #[test]
    fn liuren_takes_branches_in_hanzi_or_pinyin() {
        let cli = parse(&[
            "liuren",
            "--birth",
            "1990-05-15 10:30",
            "--hour-branch",
            "子",
            "--month-general",
            "Hai",
            "--nobleman",
            "night",
            "--nobleman-table",
            "jia-yang",
            "--shehai",
            "meng-zhong-ji",
        ])
        .expect("liuren must parse");
        match cli.command {
            Commands::Liuren(cmd) => {
                assert_eq!(cmd.hour_branch, Some(eon_saju::EarthlyBranch::Zi));
                assert_eq!(cmd.month_general, Some(eon_saju::EarthlyBranch::Hai));
                assert_eq!(cmd.format, EngineFormat::Json);
            }
            other => panic!("unexpected command: {other:?}"),
        }
        assert!(parse(&["liuren", "--birth", "1990-05-15", "--month-general", "x"]).is_err());
    }

    #[test]
    fn qimen_accepts_a_divination_moment_and_a_known_question_only() {
        assert!(parse(&[
            "qimen",
            "--birth",
            "1990-05-15 10:30",
            "--at",
            "2026-11-20 15:00",
            "--question",
            "wealth"
        ])
        .is_ok());
        assert!(parse(&[
            "qimen",
            "--birth",
            "1990-05-15 10:30",
            "--question",
            "lottery"
        ])
        .is_err());
    }
}
