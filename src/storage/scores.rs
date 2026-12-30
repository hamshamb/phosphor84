use crate::cabinets::Cabinet;
use crate::engine::game::Game;
use crate::engine::rules::{Goal, Mode, Ranking};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCORES_VERSION: u32 = 1;
pub const RULESET_VERSION: u32 = 1;
pub const MAX_RECORDS: usize = 20;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub initials: String,
    pub score: u64,
    pub lines: u32,
    pub start_level: u32,
    pub end_level: u32,
    pub seconds: f64,
    pub clears: [u32; 4],
    pub date: String,
    pub ruleset: String,
}

impl Record {
    pub fn from_game(cab: &Cabinet, g: &Game, initials: &str, date: String) -> Record {
        Record {
            initials: initials.to_string(),
            score: g.score,
            lines: g.lines,
            start_level: g.setup.start_level,
            end_level: g.level,
            seconds: g.seconds(),
            clears: g.stats.clears,
            date,
            ruleset: format!("{}/{}", cab.key, RULESET_VERSION),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScoreBook {
    pub version: u32,
    pub boards: BTreeMap<String, Vec<Record>>,
}

/// Leaderboard key. Scoring systems never share a board: each cabinet and mode is separate,
/// and endless games started at level ten or above rank apart from low starts.
pub fn category(cab: &Cabinet, mode: &Mode, start_level: u32) -> String {
    let bucket = if mode.goal == Goal::Endless && start_level >= 10 {
        "/start10"
    } else {
        ""
    };
    format!("{}/{}{}", cab.key, mode.key, bucket)
}

pub fn category_label(key: &str) -> &'static str {
    if key.ends_with("/start10") {
        "START 10+"
    } else {
        ""
    }
}

fn better(ranking: Ranking, a: &Record, b: &Record) -> bool {
    match ranking {
        Ranking::Score => a.score > b.score || a.score == b.score && a.lines > b.lines,
        Ranking::Time => a.seconds < b.seconds,
    }
}

impl ScoreBook {
    pub fn new() -> Self {
        ScoreBook {
            version: SCORES_VERSION,
            boards: BTreeMap::new(),
        }
    }

    pub fn board(&self, key: &str) -> &[Record] {
        self.boards.get(key).map_or(&[], |v| v.as_slice())
    }

    pub fn best(&self, key: &str) -> Option<&Record> {
        self.board(key).first()
    }

    /// The rank (0-based) a record would take, if it makes the board.
    pub fn rank_for(&self, key: &str, ranking: Ranking, rec: &Record) -> Option<usize> {
        let board = self.board(key);
        let rank = board
            .iter()
            .position(|r| better(ranking, rec, r))
            .unwrap_or(board.len());
        (rank < MAX_RECORDS).then_some(rank)
    }

    pub fn insert(&mut self, key: &str, ranking: Ranking, rec: Record) -> Option<usize> {
        let rank = self.rank_for(key, ranking, &rec)?;
        let board = self.boards.entry(key.to_string()).or_default();
        board.insert(rank, rec);
        board.truncate(MAX_RECORDS);
        Some(rank)
    }

    pub fn clear_cabinet(&mut self, cab_key: &str) {
        let prefix = format!("{cab_key}/");
        self.boards.retain(|k, _| !k.starts_with(&prefix));
    }

    pub fn clear_all(&mut self) {
        self.boards.clear();
    }

    pub fn sanitize(&mut self, ranking_of: impl Fn(&str) -> Ranking) {
        for (key, board) in &mut self.boards {
            let ranking = ranking_of(key);
            board.retain(|r| r.seconds.is_finite());
            board.sort_by(|a, b| {
                if better(ranking, a, b) {
                    std::cmp::Ordering::Less
                } else if better(ranking, b, a) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            board.truncate(MAX_RECORDS);
        }
        self.version = SCORES_VERSION;
    }
}

/// Today's date as YYYY-MM-DD from the system clock (UTC), without a date library.
pub fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    civil_date(secs / 86_400)
}

pub fn civil_date(days: u64) -> String {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}
