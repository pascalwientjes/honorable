use serde::{Deserialize, Serialize};

pub const MAX_PLAYERS: usize = 5;
const BLAST_DAMAGE: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerCount {
    /// Two players play the 1v1 Premier format; three to five play Twin Suns.
    Two,
    Three,
    Four,
    Five,
}

impl PlayerCount {
    pub const ALL: [PlayerCount; 4] = [
        PlayerCount::Two,
        PlayerCount::Three,
        PlayerCount::Four,
        PlayerCount::Five,
    ];

    pub fn get(self) -> usize {
        match self {
            PlayerCount::Two => 2,
            PlayerCount::Three => 3,
            PlayerCount::Four => 4,
            PlayerCount::Five => 5,
        }
    }

    /// 1v1 Premier: only Initiative and Pass, and one leader.
    pub fn is_premier(self) -> bool {
        self == PlayerCount::Two
    }
}

/// How a player's panel is turned, so each player reads it from their own side of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rotation {
    Upright,
    Right,
    UpsideDown,
    Left,
}

impl Rotation {
    pub fn degrees(self) -> i32 {
        match self {
            Rotation::Upright => 0,
            Rotation::Right => 90,
            Rotation::UpsideDown => 180,
            Rotation::Left => -90,
        }
    }

    pub fn next(self) -> Rotation {
        match self {
            Rotation::Upright => Rotation::Right,
            Rotation::Right => Rotation::UpsideDown,
            Rotation::UpsideDown => Rotation::Left,
            Rotation::Left => Rotation::Upright,
        }
    }

    pub fn is_sideways(self) -> bool {
        matches!(self, Rotation::Right | Rotation::Left)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Token {
    Initiative,
    Blast,
    Plan,
    Pass,
}

impl Token {
    /// The three tokens only one player per round can hold; any number of players can pass.
    pub const CONTESTED: [Token; 3] = [Token::Initiative, Token::Blast, Token::Plan];
}

/// A device setting, kept across games.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenMode {
    /// The app tracks the Initiative, Blast, Plan and Pass tokens and the rounds.
    #[default]
    InApp,
    /// The players use physical tokens; the app tracks no tokens or rounds and only offers Blast damage.
    Physical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EpicAction {
    Base,
    Leader1,
    Leader2,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    pub damage: u32,
    pub base_id: Option<String>,
    pub rotation: Rotation,
    pub claimed_token: Option<Token>,
    pub base_epic_used: bool,
    pub leader1_epic_used: bool,
    pub leader2_epic_used: bool,
}

impl Player {
    fn new(rotation: Rotation) -> Self {
        Self {
            damage: 0,
            base_id: None,
            rotation,
            claimed_token: None,
            base_epic_used: false,
            leader1_epic_used: false,
            leader2_epic_used: false,
        }
    }

    pub fn is_epic_used(&self, action: EpicAction) -> bool {
        match action {
            EpicAction::Base => self.base_epic_used,
            EpicAction::Leader1 => self.leader1_epic_used,
            EpicAction::Leader2 => self.leader2_epic_used,
        }
    }

    fn reset_for_new_game(&mut self) {
        self.damage = 0;
        self.claimed_token = None;
        self.base_epic_used = false;
        self.leader1_epic_used = false;
        self.leader2_epic_used = false;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimOutcome {
    /// Nothing changed: the token is held by someone else, or the player already holds another one.
    Rejected,
    Claimed,
    Released,
    /// The claim was made and every player now holds a token, so the round can end.
    ClaimedAndRoundReady,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenState {
    Available,
    HeldByMe,
    Unavailable,
}

/// The game clock keeps timestamps instead of counting ticks, so it stays right while the page is in the
/// background and every open tab shows the same time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clock {
    /// Time counted before the clock last started, in milliseconds.
    counted_ms: u64,
    /// When the clock last started; `None` while it is paused.
    running_since_ms: Option<u64>,
}

impl Clock {
    fn started_at(now_ms: u64) -> Self {
        Self {
            counted_ms: 0,
            running_since_ms: Some(now_ms),
        }
    }

    pub fn elapsed_seconds(&self, now_ms: u64) -> u64 {
        let running_ms = self
            .running_since_ms
            .map_or(0, |since| now_ms.saturating_sub(since));
        (self.counted_ms + running_ms) / 1000
    }

    pub fn is_paused(&self) -> bool {
        self.running_since_ms.is_none()
    }

    fn toggle_pause(&mut self, now_ms: u64) {
        match self.running_since_ms.take() {
            Some(since) => self.counted_ms += now_ms.saturating_sub(since),
            None => self.running_since_ms = Some(now_ms),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub player_count: PlayerCount,
    pub round: u32,
    pub clock: Clock,
    pub previous_initiative_player: Option<usize>,
    pub players: [Player; MAX_PLAYERS],
}

pub fn default_rotations(count: PlayerCount, is_landscape: bool) -> [Rotation; MAX_PLAYERS] {
    use Rotation::*;
    match (count, is_landscape) {
        (PlayerCount::Two, true) => [Right, Left, Upright, Upright, Upright],
        (PlayerCount::Two, false) => [UpsideDown, Upright, Upright, Upright, Upright],
        (PlayerCount::Three, true) => [UpsideDown, UpsideDown, Upright, Upright, Upright],
        (PlayerCount::Three, false) => [Right, Left, Upright, Upright, Upright],
        (PlayerCount::Four, true) => [UpsideDown, UpsideDown, Upright, Upright, Upright],
        (PlayerCount::Four, false) => [Right, Left, Right, Left, Upright],
        (PlayerCount::Five, _) => [UpsideDown, UpsideDown, Right, Upright, Left],
    }
}

impl Game {
    pub fn new(is_landscape: bool, now_ms: u64) -> Self {
        let count = PlayerCount::Four;
        let rotations = default_rotations(count, is_landscape);
        Self {
            player_count: count,
            round: 1,
            clock: Clock::started_at(now_ms),
            previous_initiative_player: None,
            players: rotations.map(Player::new),
        }
    }

    pub fn active_players(&self) -> &[Player] {
        &self.players[..self.player_count.get()]
    }

    pub fn change_damage(&mut self, player: usize, delta: i32) {
        let damage = &mut self.players[player].damage;
        *damage = damage.saturating_add_signed(delta);
    }

    pub fn toggle_epic_action(&mut self, player: usize, action: EpicAction) {
        let player = &mut self.players[player];
        let flag = match action {
            EpicAction::Base => &mut player.base_epic_used,
            EpicAction::Leader1 => &mut player.leader1_epic_used,
            EpicAction::Leader2 => &mut player.leader2_epic_used,
        };
        *flag = !*flag;
    }

    pub fn rotate(&mut self, player: usize) {
        let rotation = &mut self.players[player].rotation;
        *rotation = rotation.next();
    }

    pub fn apply_default_rotations(&mut self, is_landscape: bool) {
        let rotations = default_rotations(self.player_count, is_landscape);
        for (player, rotation) in self.players.iter_mut().zip(rotations) {
            player.rotation = rotation;
        }
    }

    pub fn set_player_count(&mut self, count: PlayerCount, is_landscape: bool) {
        self.player_count = count;
        self.apply_default_rotations(is_landscape);
        // A seat that leaves the table hands its token back, so no token is held twice when it returns.
        for player in &mut self.players[count.get()..] {
            player.claimed_token = None;
        }
        // Switching to Premier hands back Blast and Plan, which that format doesn't use.
        if count.is_premier() {
            for player in &mut self.players {
                if matches!(player.claimed_token, Some(Token::Blast | Token::Plan)) {
                    player.claimed_token = None;
                }
            }
        }
        if self
            .previous_initiative_player
            .is_some_and(|player| player >= count.get())
        {
            self.previous_initiative_player = None;
        }
    }

    pub fn holder_of(&self, token: Token) -> Option<usize> {
        self.active_players()
            .iter()
            .position(|player| player.claimed_token == Some(token))
    }

    fn are_contested_tokens_all_held(&self) -> bool {
        Token::CONTESTED
            .iter()
            .all(|token| self.holder_of(*token).is_some())
    }

    /// The tokens of the format: Premier has only Initiative and Pass.
    pub fn is_token_in_play(&self, token: Token) -> bool {
        !self.player_count.is_premier() || matches!(token, Token::Initiative | Token::Pass)
    }

    pub fn token_state(&self, player: usize, token: Token) -> TokenState {
        if !self.is_token_in_play(token) {
            return TokenState::Unavailable;
        }
        let claimed = self.players[player].claimed_token;
        if claimed == Some(token) {
            return TokenState::HeldByMe;
        }
        if claimed.is_some() {
            return TokenState::Unavailable;
        }
        // In Premier a player can pass at any time; in Twin Suns only once the three contested tokens are taken.
        if token == Token::Pass && self.player_count.is_premier() {
            return TokenState::Available;
        }
        if token == Token::Pass {
            return match self.are_contested_tokens_all_held() {
                true => TokenState::Available,
                false => TokenState::Unavailable,
            };
        }
        match self.holder_of(token) {
            Some(_) => TokenState::Unavailable,
            None => TokenState::Available,
        }
    }

    /// Claiming the token a player already holds releases it, except a pass in Twin Suns, which is final.
    /// Claiming Blast deals 1 damage to every other active player; releasing it takes that damage back.
    pub fn claim_token(&mut self, player: usize, token: Token) -> ClaimOutcome {
        match self.token_state(player, token) {
            TokenState::Unavailable => ClaimOutcome::Rejected,
            TokenState::HeldByMe if token == Token::Pass && !self.player_count.is_premier() => {
                ClaimOutcome::Rejected
            }
            TokenState::HeldByMe => {
                self.players[player].claimed_token = None;
                if token == Token::Blast {
                    self.change_others_damage(player, -BLAST_DAMAGE);
                }
                ClaimOutcome::Released
            }
            TokenState::Available => {
                self.players[player].claimed_token = Some(token);
                if token == Token::Blast {
                    self.change_others_damage(player, BLAST_DAMAGE);
                }
                match self
                    .active_players()
                    .iter()
                    .all(|p| p.claimed_token.is_some())
                {
                    true => ClaimOutcome::ClaimedAndRoundReady,
                    false => ClaimOutcome::Claimed,
                }
            }
        }
    }

    /// Physical tokens mode: every tap deals Blast damage to all other active players, with no token claimed.
    pub fn deal_physical_blast(&mut self, player: usize) {
        self.change_others_damage(player, BLAST_DAMAGE);
    }

    fn change_others_damage(&mut self, claimer: usize, delta: i32) {
        let count = self.player_count.get();
        for (index, other) in self.players[..count].iter_mut().enumerate() {
            if index != claimer {
                other.damage = other.damage.saturating_add_signed(delta);
            }
        }
    }

    /// Every active player holds a token, so the round can end.
    pub fn is_round_ready(&self) -> bool {
        self.active_players()
            .iter()
            .all(|player| player.claimed_token.is_some())
    }

    /// The regroup phase: remember who had the initiative, hand all tokens back, start the next round.
    pub fn complete_round(&mut self) {
        if let Some(holder) = self.holder_of(Token::Initiative) {
            self.previous_initiative_player = Some(holder);
        }
        let count = self.player_count.get();
        for player in &mut self.players[..count] {
            player.claimed_token = None;
        }
        self.round += 1;
    }

    pub fn toggle_timer_pause(&mut self, now_ms: u64) {
        self.clock.toggle_pause(now_ms);
    }

    pub fn reset_timer(&mut self, now_ms: u64) {
        self.clock = Clock::started_at(now_ms);
    }

    pub fn average_round_seconds(&self, now_ms: u64) -> u64 {
        // Rounded to the nearest second, as in the original app.
        let round = u64::from(self.round.max(1));
        (self.clock.elapsed_seconds(now_ms) + round / 2) / round
    }

    /// A new game keeps the chosen bases and player count; damage, tokens, epic actions and the clock reset.
    pub fn reset_game(&mut self, is_landscape: bool, now_ms: u64) {
        self.round = 1;
        self.reset_timer(now_ms);
        self.previous_initiative_player = None;
        for player in &mut self.players {
            player.reset_for_new_game();
        }
        self.apply_default_rotations(is_landscape);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_with(count: PlayerCount) -> Game {
        let mut game = Game::new(false, 0);
        game.set_player_count(count, false);
        game
    }

    #[test]
    fn damage_never_goes_below_zero() {
        let mut game = Game::new(false, 0);
        game.change_damage(0, -1);
        assert_eq!(game.players[0].damage, 0);
        game.change_damage(0, 3);
        game.change_damage(0, -1);
        assert_eq!(game.players[0].damage, 2);
    }

    #[test]
    fn blast_damages_every_other_active_player_only() {
        let mut game = game_with(PlayerCount::Three);
        assert_eq!(game.claim_token(1, Token::Blast), ClaimOutcome::Claimed);
        let damage: Vec<u32> = game.players.iter().map(|p| p.damage).collect();
        assert_eq!(damage, vec![1, 0, 1, 0, 0]);
    }

    #[test]
    fn releasing_blast_takes_its_damage_back() {
        let mut game = game_with(PlayerCount::Three);
        game.change_damage(2, 4);
        game.claim_token(1, Token::Blast);
        assert_eq!(game.claim_token(1, Token::Blast), ClaimOutcome::Released);
        let damage: Vec<u32> = game.players.iter().map(|p| p.damage).collect();
        assert_eq!(damage, vec![0, 0, 4, 0, 0]);
    }

    #[test]
    fn physical_blast_damages_others_on_every_tap_without_claiming() {
        let mut game = game_with(PlayerCount::Four);
        game.deal_physical_blast(0);
        game.deal_physical_blast(0);
        let damage: Vec<u32> = game.players.iter().map(|p| p.damage).collect();
        assert_eq!(damage, vec![0, 2, 2, 2, 0]);
        assert!(
            game.active_players()
                .iter()
                .all(|p| p.claimed_token.is_none())
        );
        assert_eq!(game.round, 1);
    }

    #[test]
    fn contested_token_cannot_be_taken_twice() {
        let mut game = game_with(PlayerCount::Four);
        game.claim_token(0, Token::Initiative);
        assert_eq!(
            game.claim_token(1, Token::Initiative),
            ClaimOutcome::Rejected
        );
        assert_eq!(game.players[1].claimed_token, None);
    }

    #[test]
    fn player_holds_at_most_one_token_and_can_release_it() {
        let mut game = game_with(PlayerCount::Four);
        game.claim_token(0, Token::Plan);
        assert_eq!(
            game.claim_token(0, Token::Initiative),
            ClaimOutcome::Rejected
        );
        assert_eq!(game.claim_token(0, Token::Plan), ClaimOutcome::Released);
        assert_eq!(
            game.claim_token(0, Token::Initiative),
            ClaimOutcome::Claimed
        );
    }

    #[test]
    fn pass_opens_only_after_the_three_contested_tokens_and_is_final() {
        let mut game = game_with(PlayerCount::Four);
        assert_eq!(game.token_state(3, Token::Pass), TokenState::Unavailable);
        game.claim_token(0, Token::Initiative);
        game.claim_token(1, Token::Blast);
        game.claim_token(2, Token::Plan);
        assert_eq!(game.token_state(3, Token::Pass), TokenState::Available);
        assert_eq!(
            game.claim_token(3, Token::Pass),
            ClaimOutcome::ClaimedAndRoundReady
        );
        assert_eq!(game.claim_token(3, Token::Pass), ClaimOutcome::Rejected);
    }

    #[test]
    fn completing_a_round_remembers_initiative_and_returns_tokens() {
        let mut game = game_with(PlayerCount::Three);
        game.claim_token(2, Token::Initiative);
        game.claim_token(0, Token::Blast);
        assert_eq!(
            game.claim_token(1, Token::Plan),
            ClaimOutcome::ClaimedAndRoundReady
        );
        game.complete_round();
        assert_eq!(game.round, 2);
        assert_eq!(game.previous_initiative_player, Some(2));
        assert!(
            game.active_players()
                .iter()
                .all(|p| p.claimed_token.is_none())
        );
    }

    #[test]
    fn inactive_players_do_not_block_the_round() {
        let mut game = game_with(PlayerCount::Three);
        game.claim_token(0, Token::Initiative);
        game.claim_token(1, Token::Blast);
        assert_eq!(
            game.claim_token(2, Token::Plan),
            ClaimOutcome::ClaimedAndRoundReady
        );
    }

    #[test]
    fn shrinking_the_table_forgets_initiative_of_a_removed_seat() {
        let mut game = game_with(PlayerCount::Five);
        game.previous_initiative_player = Some(4);
        game.set_player_count(PlayerCount::Four, false);
        assert_eq!(game.previous_initiative_player, None);
    }

    #[test]
    fn seat_leaving_the_table_hands_its_token_back() {
        let mut game = game_with(PlayerCount::Five);
        game.claim_token(4, Token::Initiative);
        game.set_player_count(PlayerCount::Four, false);
        game.claim_token(0, Token::Initiative);
        game.set_player_count(PlayerCount::Five, false);
        assert_eq!(game.players[4].claimed_token, None);
        assert_eq!(game.holder_of(Token::Initiative), Some(0));
    }

    #[test]
    fn premier_has_only_initiative_and_pass() {
        let game = game_with(PlayerCount::Two);
        assert_eq!(
            game.token_state(0, Token::Initiative),
            TokenState::Available
        );
        assert_eq!(game.token_state(0, Token::Pass), TokenState::Available);
        assert_eq!(game.token_state(0, Token::Blast), TokenState::Unavailable);
        assert_eq!(game.token_state(0, Token::Plan), TokenState::Unavailable);
    }

    #[test]
    fn premier_pass_can_be_taken_back() {
        let mut game = game_with(PlayerCount::Two);
        assert_eq!(game.claim_token(0, Token::Pass), ClaimOutcome::Claimed);
        assert_eq!(game.claim_token(0, Token::Pass), ClaimOutcome::Released);
        assert_eq!(game.players[0].claimed_token, None);
    }

    #[test]
    fn premier_round_ends_when_both_players_hold_a_token() {
        let mut game = game_with(PlayerCount::Two);
        assert_eq!(
            game.claim_token(1, Token::Initiative),
            ClaimOutcome::Claimed
        );
        assert_eq!(
            game.claim_token(0, Token::Pass),
            ClaimOutcome::ClaimedAndRoundReady
        );
        game.complete_round();
        assert_eq!(game.previous_initiative_player, Some(1));
        assert_eq!(game.round, 2);
    }

    #[test]
    fn switching_to_premier_hands_back_blast_and_plan() {
        let mut game = game_with(PlayerCount::Four);
        game.claim_token(0, Token::Plan);
        game.claim_token(1, Token::Initiative);
        game.set_player_count(PlayerCount::Two, false);
        assert_eq!(game.players[0].claimed_token, None);
        assert_eq!(game.players[1].claimed_token, Some(Token::Initiative));
    }

    #[test]
    fn twin_suns_pass_stays_final() {
        let mut game = game_with(PlayerCount::Four);
        game.claim_token(0, Token::Initiative);
        game.claim_token(1, Token::Blast);
        game.claim_token(2, Token::Plan);
        game.claim_token(3, Token::Pass);
        assert_eq!(game.claim_token(3, Token::Pass), ClaimOutcome::Rejected);
    }

    #[test]
    fn premier_seats_face_each_other() {
        let game = game_with(PlayerCount::Two);
        assert_eq!(
            [game.players[0].rotation, game.players[1].rotation],
            [Rotation::UpsideDown, Rotation::Upright]
        );
    }

    #[test]
    fn reset_game_keeps_bases_and_count() {
        let mut game = game_with(PlayerCount::Five);
        game.players[0].base_id = Some("SOR_025".into());
        game.change_damage(0, 7);
        game.toggle_epic_action(0, EpicAction::Leader2);
        game.claim_token(0, Token::Plan);
        game.round = 4;
        game.reset_game(false, 900_000);
        assert_eq!(game.player_count, PlayerCount::Five);
        assert_eq!(game.players[0].base_id.as_deref(), Some("SOR_025"));
        assert_eq!(game.players[0].damage, 0);
        assert!(!game.players[0].is_epic_used(EpicAction::Leader2));
        assert_eq!(game.players[0].claimed_token, None);
        assert_eq!((game.round, game.clock.elapsed_seconds(900_000)), (1, 0));
    }

    #[test]
    fn clock_counts_from_timestamps_and_stops_while_paused() {
        let mut game = Game::new(false, 10_000);
        assert_eq!(game.clock.elapsed_seconds(12_500), 2);
        game.toggle_timer_pause(12_500);
        assert!(game.clock.is_paused());
        assert_eq!(game.clock.elapsed_seconds(99_000), 2);
        game.toggle_timer_pause(100_000);
        assert_eq!(game.clock.elapsed_seconds(101_000), 3);
    }

    #[test]
    fn average_round_time_rounds_to_the_nearest_second() {
        let mut game = Game::new(false, 0);
        game.round = 4;
        assert_eq!(game.average_round_seconds(10_000), 3);
    }

    #[test]
    fn rotation_cycles_clockwise() {
        let mut game = Game::new(false, 0);
        game.players[0].rotation = Rotation::Upright;
        let degrees: Vec<i32> = (0..4)
            .map(|_| {
                game.rotate(0);
                game.players[0].rotation.degrees()
            })
            .collect();
        assert_eq!(degrees, vec![90, 180, -90, 0]);
    }
}
