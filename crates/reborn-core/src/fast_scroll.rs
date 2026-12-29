//! Fast scrolling's settings (Y2Reborn #256, #171): how quick a spin must be before a long list
//! steps by letter, how long the letter stays after the last detent, whether the album views
//! step by letter at all, and how far the wheel moves a list (Wheel Speed).
use serde::{Deserialize, Serialize};

/// The levels of Letters Start, Easier to Harder (13 since 9.3.57; 7 before, saved as
/// `letters_start`), then Off.
pub const LETTERS_START_LEVELS: u8 = 14;
/// The level of the hardest spin that still brings letters.
const LETTERS_START_HARDEST: u8 = LETTERS_START_LEVELS - 2;
/// The level at which no spin brings letters.
const LETTERS_START_OFF: u8 = LETTERS_START_LEVELS - 1;
/// Letters Start's default level, Normal.
pub const LETTERS_START_NORMAL: u8 = 6;
/// Letters Stay's range and step, in milliseconds.
pub const LETTERS_STAY_MIN_MS: u16 = 500;
pub const LETTERS_STAY_MAX_MS: u16 = 2_000;
pub const LETTERS_STAY_STEP_MS: u16 = 100;

/// Per level (Easier to Harder): the spin speed a spin must reach (the mean of the middle three
/// of its last five detent gaps), microseconds, and the detents of one rotation it needs. Spaced
/// so each level is a step of its own, from spins on the click wheel's 10.2 ms grid
/// (docs/ui/REBORN-WHEEL-CADENCE.md): no level turns a careful row-by-row turn into letters;
/// Normal turns about one quick row turn in fifteen into letters and nine fast spins in ten;
/// Hardest only a long flat-out spin; Off none.
const GATES: [(u64, u32); LETTERS_START_LEVELS as usize] = [
    (80_000, 4),
    (64_000, 4),
    (60_000, 4),
    (56_000, 4),
    (54_000, 4),
    (54_000, 5),
    (54_000, 6),
    (50_000, 6),
    (50_000, 7),
    (46_000, 7),
    (46_000, 10),
    (44_000, 10),
    (36_000, 10),
    (0, u32::MAX),
];

/// How far and how soon the wheel moves a list. One detent on its own is one row at every speed,
/// and none of them changes when letters come (Letters Start does).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WheelSpeed {
    #[default]
    Normal,
    Fast,
    Fastest,
}
impl WheelSpeed {
    /// The spin from which a detent suggests two rows: (spin speed at most, microseconds; detents
    /// at least). Normal lies under a careful turn's 82 ms; Fast and Fastest take that pace in, as
    /// turns on an Innioasis Y1 seldom go quicker (docs/ui/REBORN-WHEEL-CADENCE.md).
    pub const fn row_gate(self) -> (u64, u32) {
        match self {
            Self::Normal => (66_000, 4),
            Self::Fast => (90_000, 3),
            Self::Fastest => (100_000, 2),
        }
    }

    /// A pause this long ends a rotation, microseconds: the next detent is isolated again. The
    /// wheel of a Y1 hitches for up to 274 ms in the middle of a turn; Fast and Fastest go on.
    pub const fn pause_us(self) -> u64 {
        match self {
            Self::Normal => 220_000,
            Self::Fast | Self::Fastest => 300_000,
        }
    }

    /// The rows one detent moves a long list, for the steps the wheel suggests.
    pub fn rows(self, suggested: i32) -> i32 {
        match (self, suggested) {
            (Self::Normal, n) => n,
            (_, ..=1) => 1,
            (Self::Fast, 2) => 3,
            (Self::Fast, 3) => 4,
            (Self::Fast, _) => 5,
            (Self::Fastest, 2) => 4,
            (Self::Fastest, 3) => 6,
            (Self::Fastest, _) => 8,
        }
    }

    /// The rows one detent moves a short menu: two at most, so a spin does not fly past it.
    pub fn menu_rows(self, suggested: i32) -> i32 {
        match self {
            Self::Normal => 1,
            Self::Fast | Self::Fastest => suggested.clamp(1, 2),
        }
    }

    /// How much quicker than at Normal a list and its highlight glide to the next row.
    pub fn glide(self) -> f32 {
        match self {
            Self::Normal => 1.,
            Self::Fast => 1.5,
            Self::Fastest => 2.5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FastScroll {
    /// Letters Start on the seven levels before 9.3.57 (0 to 6, 3 Normal): half the level, so a
    /// version from before reads a nearby level. `level` is the setting.
    pub letters_start: u8,
    /// An odd level, which `letters_start` cannot hold; an even one is
    /// `letters_start * 2` and leaves this empty, so equal settings are equal values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letters_start_odd: Option<u8>,
    /// How long the letter stays after the last detent; while it shows, each detent steps a letter.
    pub letters_stay_ms: u16,
    /// Albums (Cover Flow and the list) step by letter on a fast spin; off: by row.
    pub album_views: bool,
    /// How far and how soon the wheel moves a list by rows.
    pub wheel_speed: WheelSpeed,
}

impl Default for FastScroll {
    fn default() -> Self {
        Self {
            letters_start: LETTERS_START_NORMAL / 2,
            letters_start_odd: None,
            letters_stay_ms: 700,
            album_views: true,
            wheel_speed: WheelSpeed::Normal,
        }
    }
}

impl FastScroll {
    /// The spin Letters Start asks for: (spin speed at most, detents at least).
    pub fn gate(self) -> (u64, u32) {
        GATES[usize::from(self.level())]
    }

    /// Letters Start, 0 (Easiest) to `LETTERS_START_HARDEST`, then `LETTERS_START_OFF`.
    pub fn level(self) -> u8 {
        self.letters_start_odd
            .unwrap_or(
                self.letters_start
                    .saturating_mul(2)
                    .min(LETTERS_START_HARDEST),
            )
            .min(LETTERS_START_OFF)
    }

    /// These settings with Letters Start at `level`.
    pub fn with_level(self, level: u8) -> Self {
        let level = level.min(LETTERS_START_LEVELS - 1);
        Self {
            letters_start: level / 2,
            letters_start_odd: (level % 2 == 1).then_some(level),
            ..self
        }
    }

    /// Letters Stay as a duration, kept inside its range.
    pub fn stay(self) -> std::time::Duration {
        std::time::Duration::from_millis(u64::from(
            self.letters_stay_ms
                .clamp(LETTERS_STAY_MIN_MS, LETTERS_STAY_MAX_MS),
        ))
    }

    /// Letters Start in words: the ends and Normal by name, the levels between counted from
    /// Normal ("-2", "+3"), and Off.
    pub fn start_label(self) -> String {
        let level = self.level();
        match level {
            0 => "Easiest".into(),
            LETTERS_START_NORMAL => "Normal".into(),
            LETTERS_START_HARDEST => "Hardest".into(),
            LETTERS_START_OFF => "Off".into(),
            l if l < LETTERS_START_NORMAL => format!("-{}", LETTERS_START_NORMAL - l),
            l => format!("+{}", l - LETTERS_START_NORMAL),
        }
    }

    /// Letters Stay in words: "0.7 s".
    pub fn stay_label(self) -> String {
        let ms = self.stay().as_millis();
        format!("{}.{} s", ms / 1000, ms % 1000 / 100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_normal() {
        let d = FastScroll::default();
        assert_eq!(d.gate(), (54_000, 6));
        assert_eq!(d.stay(), std::time::Duration::from_millis(700));
        assert_eq!(
            (d.start_label().as_str(), d.stay_label().as_str()),
            ("Normal", "0.7 s")
        );
    }

    #[test]
    fn harder_levels_ask_for_a_quicker_longer_spin() {
        for pair in GATES.windows(2) {
            // Harder: a quicker spin, or as quick and longer.
            let harder = pair[1].0 < pair[0].0 || pair[1].1 > pair[0].1;
            assert!(
                harder && pair[1].0 <= pair[0].0 && pair[1].1 >= pair[0].1,
                "{pair:?}"
            );
        }
        let wild = FastScroll {
            letters_start: 200,
            letters_stay_ms: 9_000,
            ..FastScroll::default()
        };
        assert_eq!(wild.gate(), (36_000, 10));
        assert_eq!(wild.stay_label(), "2.0 s");
    }

    #[test]
    fn every_level_keeps_a_nearby_level_for_older_versions() {
        let d = FastScroll::default();
        let labels: Vec<String> = (0..LETTERS_START_LEVELS)
            .map(|l| d.with_level(l).start_label())
            .collect();
        assert_eq!(
            labels,
            [
                "Easiest", "-5", "-4", "-3", "-2", "-1", "Normal", "+1", "+2", "+3", "+4", "+5",
                "Hardest", "Off"
            ]
        );
        for level in 0..LETTERS_START_LEVELS {
            let f = d.with_level(level);
            assert_eq!(f.level(), level);
            // A version from before reads the old field: half the level, 0 to 6.
            assert_eq!(f.letters_start, level / 2);
            let json = serde_json::to_string(&f).unwrap();
            let saved: FastScroll = serde_json::from_str(&json).unwrap();
            assert_eq!(saved, f);
        }
        assert_eq!(
            d.with_level(LETTERS_START_NORMAL),
            d,
            "Normal again is the default"
        );
        // Saved before 9.3.57: Firm (4 of 7) reads as +2 of 13.
        let firm: FastScroll = serde_json::from_str(r#"{"letters_start":4}"#).unwrap();
        assert_eq!(firm.start_label(), "+2");
    }

    #[test]
    fn off_comes_after_hardest_and_no_spin_reaches_it() {
        let off = FastScroll::default().with_level(LETTERS_START_LEVELS - 1);
        assert_eq!(off.start_label(), "Off");
        assert_eq!(off.gate(), (0, u32::MAX));
        let hardest = off.with_level(LETTERS_START_LEVELS - 2);
        assert_eq!(hardest.start_label(), "Hardest");
        assert_eq!(hardest.gate(), (36_000, 10));
        let json = serde_json::to_string(&off).unwrap();
        assert_eq!(serde_json::from_str::<FastScroll>(&json).unwrap(), off);
        // A version from before Off reads Hardest, by either field.
        assert_eq!((off.letters_start, off.letters_start_odd), (6, Some(13)));
    }

    #[test]
    fn older_settings_read_with_the_defaults() {
        let partial: FastScroll = serde_json::from_str(r#"{"letters_stay_ms":1200}"#).unwrap();
        assert_eq!(partial.letters_start, 3);
        assert!(partial.album_views);
    }

    #[test]
    fn normal_wheel_speed_moves_exactly_what_the_wheel_suggests() {
        for suggested in 1..=8 {
            assert_eq!(WheelSpeed::Normal.rows(suggested), suggested);
            assert_eq!(WheelSpeed::Normal.menu_rows(suggested), 1);
        }
        assert_eq!(WheelSpeed::Normal.glide(), 1.);
        assert_eq!(FastScroll::default().wheel_speed, WheelSpeed::Normal);
        // Settings saved before Wheel Speed keep the wheel they had.
        let saved: FastScroll = serde_json::from_str(r#"{"letters_start":4}"#).unwrap();
        assert_eq!(saved.wheel_speed, WheelSpeed::Normal);
    }

    #[test]
    fn faster_wheel_speeds_move_further_and_a_single_step_stays_one_row() {
        let (normal, fast, fastest) = (WheelSpeed::Normal, WheelSpeed::Fast, WheelSpeed::Fastest);
        for speed in [normal, fast, fastest] {
            assert_eq!(speed.rows(1), 1);
            assert_eq!(speed.menu_rows(1), 1);
        }
        for suggested in 2..=4 {
            assert!(normal.rows(suggested) < fast.rows(suggested));
            assert!(fast.rows(suggested) < fastest.rows(suggested));
            // A short menu must not fly past its rows.
            assert_eq!(fast.menu_rows(suggested), 2);
            assert_eq!(fastest.menu_rows(suggested), 2);
        }
        assert!(normal.row_gate().0 < fast.row_gate().0);
        assert!(fast.row_gate().0 < fastest.row_gate().0);
        assert!(fast.row_gate().1 < normal.row_gate().1);
        assert!(normal.glide() < fast.glide() && fast.glide() < fastest.glide());
    }
}
