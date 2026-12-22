//! The rules of a free-for-all tournament: players, rounds, seating, scores, standings and prizes.
//! Randomness comes in as a `random_below(n)` function, so tests can fix it.

use serde::{Deserialize, Serialize};

pub const MIN_PLAYERS: usize = 3;
pub const MIN_ROUNDS: u32 = 1;
pub const MAX_ROUNDS: u32 = 12;
pub const DEFAULT_ROUNDS: u32 = 3;
/// The player database stores names of at most this many characters.
pub const MAX_NAME_LENGTH: usize = 28;
/// Booster split over the top three places.
const PRIZE_WEIGHTS: [u32; 3] = [3, 2, 1];

/// A table of five plays for up to 4 points; tables of three and four for up to 3.
pub fn max_points(table_size: usize) -> u32 {
    match table_size {
        5 => 4,
        _ => 3,
    }
}

/// Tables favour four players, then three or five, as in the original manager.
pub fn table_sizes(player_count: usize) -> Vec<usize> {
    let mut sizes = Vec::new();
    let mut left = player_count;
    while left > 0 {
        if (3..=5).contains(&left) {
            sizes.push(left);
            left = 0;
        } else if left.is_multiple_of(4) {
            sizes.push(4);
            left -= 4;
        } else if left % 4 == 1 && left >= 5 {
            sizes.push(5);
            left -= 5;
        } else if left % 4 == 2 && left >= 6 {
            sizes.extend([3, 3]);
            left -= 6;
        } else {
            let size = left.min(4);
            sizes.push(size);
            left -= size;
        }
    }
    sizes
}

/// Names as the player database keeps them: trimmed, single spaces, at most 28 characters.
pub fn clean_name(raw: &str) -> String {
    raw.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_NAME_LENGTH)
        .collect()
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn shuffle<T>(items: &mut [T], random_below: &mut impl FnMut(usize) -> usize) {
    for i in (1..items.len()).rev() {
        items.swap(i, random_below(i + 1));
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    pub players: Vec<String>,
    /// One entry per player, in seat order; `None` until scored.
    pub scores: Vec<Option<u32>>,
}

impl Table {
    pub fn new(players: Vec<String>) -> Self {
        let scores = vec![None; players.len()];
        Self { players, scores }
    }

    pub fn max_points(&self) -> u32 {
        max_points(self.players.len())
    }

    pub fn scored_count(&self) -> usize {
        self.scores.iter().filter(|score| score.is_some()).count()
    }

    pub fn is_scored(&self) -> bool {
        self.scored_count() == self.players.len()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Round {
    pub number: u32,
    pub tables: Vec<Table>,
    pub is_locked: bool,
}

impl Round {
    pub fn missing_scores(&self) -> usize {
        self.tables
            .iter()
            .map(|table| table.players.len() - table.scored_count())
            .sum()
    }

    fn score_of(&self, name: &str) -> Option<u32> {
        self.tables.iter().find_map(|table| {
            let seat = table.players.iter().position(|player| player == name)?;
            table.scores[seat]
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddPlayerError {
    Empty,
    Duplicate,
    Started,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    pub name: String,
    pub points: u32,
    pub rounds_played: u32,
    /// Points in the last locked round the player played.
    pub last_points: Option<u32>,
    /// Players level on points share a rank.
    pub rank: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prize {
    pub name: String,
    pub points: u32,
    pub rank: usize,
    pub boosters: u32,
    /// Level on points with another player, so the prize order between them was drawn by lot.
    pub is_tied: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tournament {
    pub session_id: String,
    #[serde(default)]
    pub started_at: String,
    #[serde(default)]
    pub day: String,
    pub round_count: u32,
    pub players: Vec<String>,
    pub rounds: Vec<Round>,
    /// The final order of the prize places, ties drawn by lot once when the last round is locked.
    pub prize_order: Option<Vec<String>>,
    /// Filled with the demo players: such a tournament is not counted in the player database.
    #[serde(default)]
    pub demo: bool,
}

impl Tournament {
    pub fn new(session_id: String) -> Self {
        Self {
            session_id,
            started_at: String::new(),
            day: String::new(),
            round_count: DEFAULT_ROUNDS,
            players: Vec::new(),
            rounds: Vec::new(),
            prize_order: None,
            demo: false,
        }
    }

    pub fn has_started(&self) -> bool {
        !self.rounds.is_empty()
    }

    pub fn locked_rounds(&self) -> usize {
        self.rounds.iter().filter(|round| round.is_locked).count()
    }

    pub fn is_finished(&self) -> bool {
        self.has_started() && self.locked_rounds() as u32 >= self.round_count
    }

    /// The round being played: the last one, while it is open.
    pub fn open_round(&self) -> Option<usize> {
        let index = self.rounds.len().checked_sub(1)?;
        (!self.rounds[index].is_locked).then_some(index)
    }

    pub fn can_start(&self) -> bool {
        !self.has_started() && self.players.len() >= MIN_PLAYERS
    }

    /// Adds a player before round 1; returns the name as stored.
    pub fn add_player(&mut self, raw: &str) -> Result<String, AddPlayerError> {
        if self.has_started() {
            return Err(AddPlayerError::Started);
        }
        let name = clean_name(raw);
        if name.is_empty() {
            return Err(AddPlayerError::Empty);
        }
        if self.has_player(&name) {
            return Err(AddPlayerError::Duplicate);
        }
        self.players.push(name.clone());
        Ok(name)
    }

    pub fn has_player(&self, name: &str) -> bool {
        self.players.iter().any(|player| same_name(player, name))
    }

    pub fn remove_player(&mut self, name: &str) {
        if !self.has_started() {
            self.players.retain(|player| !same_name(player, name));
        }
    }

    pub fn set_round_count(&mut self, count: u32) {
        if !self.has_started() {
            self.round_count = count.clamp(MIN_ROUNDS, MAX_ROUNDS);
        }
    }

    /// Seats round 1 at random.
    pub fn start(&mut self, random_below: &mut impl FnMut(usize) -> usize) -> bool {
        if !self.can_start() {
            return false;
        }
        self.seat_next_round(random_below);
        true
    }

    pub fn set_score(&mut self, round: usize, table: usize, seat: usize, points: u32) {
        if self.open_round() != Some(round) {
            return;
        }
        let Some(table) = self.rounds[round].tables.get_mut(table) else {
            return;
        };
        let max = table.max_points();
        if let Some(score) = table.scores.get_mut(seat) {
            *score = Some(points.min(max));
        }
    }

    /// Locks the open round once every player is scored, then seats the next round by score, or settles the prize
    /// order after the last one.
    pub fn lock_open_round(&mut self, random_below: &mut impl FnMut(usize) -> usize) -> bool {
        let Some(index) = self.open_round() else {
            return false;
        };
        if self.rounds[index].missing_scores() > 0 {
            return false;
        }
        self.rounds[index].is_locked = true;
        self.continue_play(random_below);
        true
    }

    /// Seats the next round or settles the prizes when the last round is locked and that hasn't happened yet, as
    /// after carrying over a session from the old manager.
    pub fn continue_play(&mut self, random_below: &mut impl FnMut(usize) -> usize) {
        if !self.has_started() || self.open_round().is_some() {
            return;
        }
        if self.is_finished() {
            if self.prize_order.is_none() {
                self.prize_order = Some(self.draw_prize_order(random_below));
            }
        } else {
            self.seat_next_round(random_below);
        }
    }

    /// Round 1 is drawn at random; later rounds seat players by points, highest first, ties in random order.
    fn seat_next_round(&mut self, random_below: &mut impl FnMut(usize) -> usize) {
        let mut order = self.players.clone();
        shuffle(&mut order, random_below);
        let points = self.points_by_player();
        order.sort_by_key(|name| std::cmp::Reverse(points(name)));
        drop(points);
        let mut tables = Vec::new();
        let mut seated = order.into_iter();
        for size in table_sizes(self.players.len()) {
            tables.push(Table::new(seated.by_ref().take(size).collect()));
        }
        self.rounds.push(Round {
            number: self.rounds.len() as u32 + 1,
            tables,
            is_locked: false,
        });
    }

    fn points_by_player(&self) -> impl Fn(&str) -> u32 + '_ {
        move |name| {
            self.rounds
                .iter()
                .filter(|round| round.is_locked)
                .filter_map(|round| round.score_of(name))
                .sum()
        }
    }

    /// A player's points from the locked rounds up to and including `round` (an index).
    pub fn points_through(&self, name: &str, round: usize) -> u32 {
        self.rounds
            .iter()
            .take(round + 1)
            .filter(|round| round.is_locked)
            .filter_map(|round| round.score_of(name))
            .sum()
    }

    pub fn standings(&self) -> Vec<Standing> {
        let mut standings: Vec<Standing> = self
            .players
            .iter()
            .map(|name| {
                let scores: Vec<u32> = self
                    .rounds
                    .iter()
                    .filter(|round| round.is_locked)
                    .filter_map(|round| round.score_of(name))
                    .collect();
                Standing {
                    name: name.clone(),
                    points: scores.iter().sum(),
                    rounds_played: scores.len() as u32,
                    last_points: scores.last().copied(),
                    rank: 0,
                }
            })
            .collect();
        standings.sort_by(|a, b| {
            b.points
                .cmp(&a.points)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        let points: Vec<u32> = standings.iter().map(|s| s.points).collect();
        for standing in &mut standings {
            standing.rank = 1 + points.iter().filter(|&&p| p > standing.points).count();
        }
        standings
    }

    fn draw_prize_order(&self, random_below: &mut impl FnMut(usize) -> usize) -> Vec<String> {
        let standings = self.standings();
        let mut order = Vec::new();
        let mut at = 0;
        while at < standings.len() {
            let level = standings[at].points;
            let mut group: Vec<String> = standings[at..]
                .iter()
                .take_while(|s| s.points == level)
                .map(|s| s.name.clone())
                .collect();
            at += group.len();
            shuffle(&mut group, random_below);
            order.extend(group);
        }
        order
    }

    /// Half the players' count in boosters, rounded down.
    pub fn booster_pot(&self) -> u32 {
        self.players.len() as u32 / 2
    }

    /// The top three, with their share of the pot (3 : 2 : 1; what doesn't divide goes to the top places first).
    pub fn prizes(&self) -> Vec<Prize> {
        let Some(order) = &self.prize_order else {
            return Vec::new();
        };
        let pot = self.booster_pot();
        let total: u32 = PRIZE_WEIGHTS.iter().sum();
        let mut shares = PRIZE_WEIGHTS.map(|weight| pot * weight / total);
        let left = pot - shares.iter().sum::<u32>();
        for i in 0..left as usize {
            shares[i % shares.len()] += 1;
        }
        let standings = self.standings();
        order
            .iter()
            .take(PRIZE_WEIGHTS.len())
            .enumerate()
            .filter_map(|(place, name)| {
                let standing = standings.iter().find(|s| &s.name == name)?;
                Some(Prize {
                    name: name.clone(),
                    points: standing.points,
                    rank: standing.rank,
                    boosters: shares[place],
                    is_tied: standings
                        .iter()
                        .any(|s| s.name != *name && s.points == standing.points),
                })
            })
            .collect()
    }

    pub fn boosters_for(&self, name: &str) -> u32 {
        self.prizes()
            .iter()
            .find(|prize| prize.name == name)
            .map_or(0, |prize| prize.boosters)
    }

    /// The same number of rounds, with nobody checked in yet: the players of this one come first in the check-in
    /// list instead.
    pub fn next_tournament(&self, session_id: String) -> Self {
        Self {
            session_id,
            started_at: String::new(),
            day: String::new(),
            round_count: self.round_count,
            players: Vec::new(),
            rounds: Vec::new(),
            prize_order: None,
            demo: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Always picks the first option, so shuffles are fixed.
    fn no_luck(_: usize) -> usize {
        0
    }

    fn with_players(names: &[&str]) -> Tournament {
        let mut tournament = Tournament::new("HT-1000".into());
        for name in names {
            tournament.add_player(name).unwrap();
        }
        tournament
    }

    fn score_open_round(tournament: &mut Tournament, points: impl Fn(&str) -> u32) {
        let round = tournament.open_round().unwrap();
        let seats: Vec<(usize, usize, u32)> = tournament.rounds[round]
            .tables
            .iter()
            .enumerate()
            .flat_map(|(t, table)| {
                table
                    .players
                    .iter()
                    .enumerate()
                    .map(|(s, name)| (t, s, points(name)))
                    .collect::<Vec<_>>()
            })
            .collect();
        for (table, seat, value) in seats {
            tournament.set_score(round, table, seat, value);
        }
    }

    #[test]
    fn tables_favour_four_then_three_or_five() {
        assert_eq!(table_sizes(3), vec![3]);
        assert_eq!(table_sizes(6), vec![3, 3]);
        assert_eq!(table_sizes(7), vec![4, 3]);
        assert_eq!(table_sizes(8), vec![4, 4]);
        assert_eq!(table_sizes(9), vec![5, 4]);
        assert_eq!(table_sizes(10), vec![3, 3, 4]);
        assert_eq!(table_sizes(11), vec![4, 4, 3]);
        assert_eq!(table_sizes(13), vec![5, 4, 4]);
    }

    #[test]
    fn names_are_cleaned_and_unique() {
        let mut tournament = with_players(&["Leia"]);
        assert_eq!(
            tournament.add_player("  Din   Djarin "),
            Ok("Din Djarin".into())
        );
        assert_eq!(
            tournament.add_player("leia"),
            Err(AddPlayerError::Duplicate)
        );
        assert_eq!(tournament.add_player("   "), Err(AddPlayerError::Empty));
        assert_eq!(clean_name(&"x".repeat(40)).chars().count(), MAX_NAME_LENGTH);
    }

    #[test]
    fn needs_three_players_and_locks_setup_once_started() {
        let mut tournament = with_players(&["A", "B"]);
        assert!(!tournament.start(&mut no_luck));
        tournament.add_player("C").unwrap();
        assert!(tournament.start(&mut no_luck));
        assert_eq!(tournament.add_player("D"), Err(AddPlayerError::Started));
        tournament.set_round_count(5);
        assert_eq!(tournament.round_count, DEFAULT_ROUNDS);
        tournament.remove_player("A");
        assert_eq!(tournament.players.len(), 3);
    }

    #[test]
    fn round_count_stays_between_one_and_twelve() {
        let mut tournament = Tournament::new("HT-1000".into());
        tournament.set_round_count(0);
        assert_eq!(tournament.round_count, MIN_ROUNDS);
        tournament.set_round_count(40);
        assert_eq!(tournament.round_count, MAX_ROUNDS);
    }

    #[test]
    fn a_table_of_five_scores_up_to_four() {
        let mut tournament = with_players(&["A", "B", "C", "D", "E", "F", "G", "H", "I"]);
        tournament.start(&mut no_luck);
        let five = tournament.rounds[0]
            .tables
            .iter()
            .position(|t| t.players.len() == 5)
            .unwrap();
        let four = 1 - five;
        tournament.set_score(0, five, 0, 4);
        tournament.set_score(0, four, 0, 4);
        assert_eq!(tournament.rounds[0].tables[five].scores[0], Some(4));
        assert_eq!(tournament.rounds[0].tables[four].scores[0], Some(3));
    }

    #[test]
    fn a_round_locks_only_when_everyone_is_scored() {
        let mut tournament = with_players(&["A", "B", "C", "D"]);
        tournament.start(&mut no_luck);
        tournament.set_score(0, 0, 0, 2);
        assert!(!tournament.lock_open_round(&mut no_luck));
        assert_eq!(tournament.rounds[0].missing_scores(), 3);
        score_open_round(&mut tournament, |_| 1);
        assert!(tournament.lock_open_round(&mut no_luck));
        assert_eq!(tournament.rounds.len(), 2);
        assert_eq!(tournament.open_round(), Some(1));
    }

    #[test]
    fn locked_rounds_cannot_be_rescored() {
        let mut tournament = with_players(&["A", "B", "C"]);
        tournament.start(&mut no_luck);
        score_open_round(&mut tournament, |_| 1);
        tournament.lock_open_round(&mut no_luck);
        tournament.set_score(0, 0, 0, 3);
        assert_eq!(tournament.rounds[0].tables[0].scores[0], Some(1));
    }

    #[test]
    fn later_rounds_seat_the_leaders_together() {
        let names = ["A", "B", "C", "D", "E", "F", "G", "H"];
        let mut tournament = with_players(&names);
        tournament.start(&mut no_luck);
        score_open_round(&mut tournament, |name| match name {
            "B" | "D" | "F" | "H" => 3,
            _ => 0,
        });
        tournament.lock_open_round(&mut no_luck);
        let mut first_table = tournament.rounds[1].tables[0].players.clone();
        first_table.sort();
        assert_eq!(first_table, vec!["B", "D", "F", "H"]);
    }

    #[test]
    fn points_through_a_round_ignore_later_rounds() {
        let mut tournament = with_players(&["A", "B", "C"]);
        tournament.start(&mut no_luck);
        score_open_round(&mut tournament, |_| 2);
        tournament.lock_open_round(&mut no_luck);
        score_open_round(&mut tournament, |_| 3);
        tournament.lock_open_round(&mut no_luck);
        assert_eq!(tournament.points_through("A", 0), 2);
        assert_eq!(tournament.points_through("A", 1), 5);
    }

    #[test]
    fn equal_points_list_names_regardless_of_case() {
        let mut tournament = with_players(&["Zeb", "ahsoka", "Boba"]);
        tournament.start(&mut no_luck);
        let names: Vec<String> = tournament.standings().into_iter().map(|s| s.name).collect();
        assert_eq!(names, vec!["ahsoka", "Boba", "Zeb"]);
    }

    #[test]
    fn standings_share_ranks_on_equal_points() {
        let mut tournament = with_players(&["Ahsoka", "Boba", "Cassian"]);
        tournament.start(&mut no_luck);
        score_open_round(
            &mut tournament,
            |name| if name == "Cassian" { 1 } else { 3 },
        );
        tournament.lock_open_round(&mut no_luck);
        let standings = tournament.standings();
        let summary: Vec<(&str, u32, usize)> = standings
            .iter()
            .map(|s| (s.name.as_str(), s.points, s.rank))
            .collect();
        assert_eq!(
            summary,
            vec![("Ahsoka", 3, 1), ("Boba", 3, 1), ("Cassian", 1, 3)]
        );
        assert_eq!(standings[2].last_points, Some(1));
        assert_eq!(standings[2].rounds_played, 1);
    }

    #[test]
    fn last_round_settles_prizes_three_two_one() {
        let names = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"];
        let mut tournament = with_players(&names);
        tournament.set_round_count(1);
        tournament.start(&mut no_luck);
        score_open_round(&mut tournament, |name| match name {
            "A" => 3,
            "B" => 2,
            "C" => 1,
            _ => 0,
        });
        tournament.lock_open_round(&mut no_luck);
        assert!(tournament.is_finished());
        assert_eq!(tournament.open_round(), None);
        let prizes: Vec<(String, u32)> = tournament
            .prizes()
            .into_iter()
            .map(|p| (p.name, p.boosters))
            .collect();
        // 12 players: a pot of 6, split 3 : 2 : 1.
        assert_eq!(
            prizes,
            vec![("A".into(), 3), ("B".into(), 2), ("C".into(), 1)]
        );
        assert_eq!(tournament.boosters_for("D"), 0);
    }

    #[test]
    fn a_pot_that_does_not_divide_favours_the_top_places() {
        let mut tournament = with_players(&["A", "B", "C", "D", "E", "F", "G", "H"]);
        tournament.set_round_count(1);
        tournament.start(&mut no_luck);
        score_open_round(&mut tournament, |name| match name {
            "A" => 3,
            "B" => 2,
            "C" => 1,
            _ => 0,
        });
        tournament.lock_open_round(&mut no_luck);
        // 8 players: a pot of 4; 3 : 2 : 1 gives 2, 1, 0 and the one left goes to first place.
        let boosters: Vec<u32> = tournament.prizes().iter().map(|p| p.boosters).collect();
        assert_eq!(boosters, vec![3, 1, 0]);
    }

    #[test]
    fn tied_prize_places_are_drawn_once_and_marked() {
        let mut tournament = with_players(&["A", "B", "C"]);
        tournament.set_round_count(1);
        tournament.start(&mut no_luck);
        score_open_round(&mut tournament, |_| 2);
        let mut last = |n: usize| n - 1;
        tournament.lock_open_round(&mut last);
        let prizes = tournament.prizes();
        assert!(prizes.iter().all(|p| p.is_tied && p.rank == 1));
        assert_eq!(tournament.prizes(), prizes);
    }

    #[test]
    fn a_player_is_removed_whatever_the_case_of_the_name() {
        let mut tournament = with_players(&["Captain Rex", "B", "C"]);
        tournament.remove_player("captain rex");
        assert!(!tournament.has_player("Captain Rex"));
    }

    #[test]
    fn next_tournament_keeps_round_count_and_checks_nobody_in() {
        let mut tournament = with_players(&["A", "B", "C"]);
        tournament.set_round_count(5);
        tournament.start(&mut no_luck);
        let next = tournament.next_tournament("HT-2000".into());
        assert!(next.players.is_empty());
        assert_eq!(next.round_count, 5);
        assert!(!next.has_started());
        assert_eq!(next.session_id, "HT-2000");
    }
}
