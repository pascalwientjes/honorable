use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Locale {
    #[default]
    En,
    Nl,
}

impl Locale {
    pub const ALL: [Locale; 2] = [Locale::En, Locale::Nl];

    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Nl => "nl",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Locale::En => "EN",
            Locale::Nl => "NL",
        }
    }

    /// The text for this locale, for screens that keep their English and Dutch side by side.
    pub fn pick(self, en: &'static str, nl: &'static str) -> &'static str {
        match self {
            Locale::En => en,
            Locale::Nl => nl,
        }
    }

    /// The browser's preferred language, for a first visit.
    pub fn from_language_tag(tag: &str) -> Locale {
        match tag.to_ascii_lowercase().starts_with("nl") {
            true => Locale::Nl,
            false => Locale::En,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    TokenInitiative,
    TokenInitiativeShort,
    TokenBlast,
    TokenPlan,
    TokenPass,
    PhysicalBlast,
    PhysicalBlastShort,
    BaseEpicUsed,
    Leader1EpicUsed,
    LeaderEpicUsed,
    LeaderChip,
    FormatHint,
    Leader2EpicUsed,
    RemoveDamage,
    AddDamage,
    ChangeBase,
    ViewBase,
    Damage,
    RotateBaseDetails,
    LoadingBaseEffects,
    NoBaseEffects,
    BaseEffectsUnavailable,
    Defeated,
    LoadingBases,
    BasesNotLoaded,
    OpenMenu,
    RollDie,
    FlipCoin,
    MenuTitle,
    CloseMenu,
    GameTime,
    ScreenStaysOn,
    ScreenStaysOnAfterTouch,
    PauseClock,
    ResumeClock,
    ResetClock,
    Players,
    Tokens,
    TokenModeInApp,
    TokenModePhysical,
    BaseArt,
    Off,
    On,
    Seats,
    TurnPanel,
    Change,
    PickFirstPlayer,
    NextRound,
    NewGame,
    BlastClaimed,
    NewGameStarted,
    BasesUnreachable,
    TapToClose,
    Heads,
    Tails,
    ChooseBase,
    Close,
    SearchBases,
    SearchPlaceholder,
    AllSets,
    AllAspects,
    NoAspect,
    NoBaseFound,
    RefreshBases,
    AddCustomBase,
    CustomBase,
    ImageLink,
    UseLink,
    ChooseImage,
    Language,
    BackHome,
}

pub fn t(locale: Locale, msg: Msg) -> &'static str {
    use Msg::*;
    match locale {
        Locale::En => match msg {
            TokenInitiative => "Initiative",
            TokenInitiativeShort => "Init",
            TokenBlast => "Blast",
            TokenPlan => "Plan",
            TokenPass => "Pass",
            PhysicalBlast => "Blast · +1 to everyone else",
            PhysicalBlastShort => "Blast +1",
            BaseEpicUsed => "Base epic action used",
            Leader1EpicUsed => "Leader 1 epic action used",
            LeaderEpicUsed => "Leader epic action used",
            LeaderChip => "Leader",
            FormatHint => "2 players: Premier · 3–5: Twin Suns",
            Leader2EpicUsed => "Leader 2 epic action used",
            RemoveDamage => "Remove 1 damage",
            AddDamage => "Add 1 damage",
            ChangeBase => "Change base",
            ViewBase => "View base details",
            Damage => "damage",
            RotateBaseDetails => "Rotate 90°",
            LoadingBaseEffects => "Loading base effects…",
            NoBaseEffects => "This base has no special effects.",
            BaseEffectsUnavailable => "Base effects are unavailable.",
            Defeated => "Defeated",
            LoadingBases => "Loading bases…",
            BasesNotLoaded => "Couldn't load the bases. Check your connection and tap refresh.",
            OpenMenu => "Open menu",
            RollDie => "Roll a die",
            FlipCoin => "Flip a coin",
            MenuTitle => "Game",
            CloseMenu => "Close menu",
            GameTime => "Game time",
            ScreenStaysOn => "Screen stays on",
            ScreenStaysOnAfterTouch => "Screen stays on once you touch it",
            PauseClock => "Pause clock",
            ResumeClock => "Resume clock",
            ResetClock => "Reset clock",
            Players => "Players",
            Tokens => "Tokens",
            TokenModeInApp => "In app",
            TokenModePhysical => "Physical",
            BaseArt => "Base images",
            Off => "Off",
            On => "On",
            Seats => "Seats",
            TurnPanel => "Turn panel",
            Change => "Change",
            PickFirstPlayer => "Pick first player",
            NextRound => "Next round",
            NewGame => "New game",
            BlastClaimed => "Blast: +1 damage to every other base",
            NewGameStarted => "New game: every base back to 0 damage",
            BasesUnreachable => "Couldn't reach SWUAPI, using saved bases",
            TapToClose => "Tap to close",
            Heads => "Heads",
            Tails => "Tails",
            ChooseBase => "Choose base",
            Close => "Close",
            SearchBases => "Search bases",
            SearchPlaceholder => "Name, planet or HP",
            AllSets => "All sets",
            AllAspects => "All aspects",
            NoAspect => "No aspect",
            NoBaseFound => "No base matches this search.",
            RefreshBases => "Refresh bases",
            AddCustomBase => "Add your own base (image or link)",
            CustomBase => "Custom base",
            ImageLink => "Image link",
            UseLink => "Use link",
            ChooseImage => "Choose image",
            Language => "Language",
            BackHome => "Back to SWU Arnhem",
        },
        Locale::Nl => match msg {
            TokenInitiative => "Initiative",
            TokenInitiativeShort => "Init",
            TokenBlast => "Blast",
            TokenPlan => "Plan",
            TokenPass => "Pass",
            PhysicalBlast => "Blast · +1 voor alle anderen",
            PhysicalBlastShort => "Blast +1",
            BaseEpicUsed => "Epic action van de base gebruikt",
            Leader1EpicUsed => "Epic action van leader 1 gebruikt",
            LeaderEpicUsed => "Epic action van leader gebruikt",
            LeaderChip => "Leader",
            FormatHint => "2 spelers: Premier · 3–5: Twin Suns",
            Leader2EpicUsed => "Epic action van leader 2 gebruikt",
            RemoveDamage => "1 schade eraf",
            AddDamage => "1 schade erbij",
            ChangeBase => "Base wijzigen",
            ViewBase => "Bekijk basisdetails",
            Damage => "schade",
            RotateBaseDetails => "Draai 90°",
            LoadingBaseEffects => "Basiseffecten laden…",
            NoBaseEffects => "Deze basis heeft geen speciale effecten.",
            BaseEffectsUnavailable => "Basiseffecten zijn niet beschikbaar.",
            Defeated => "Verslagen",
            LoadingBases => "Bases laden…",
            BasesNotLoaded => {
                "De bases konden niet geladen worden. Controleer je verbinding en tik op vernieuwen."
            }
            OpenMenu => "Menu openen",
            RollDie => "Dobbelsteen gooien",
            FlipCoin => "Munt opgooien",
            MenuTitle => "Spel",
            CloseMenu => "Menu sluiten",
            GameTime => "Speeltijd",
            ScreenStaysOn => "Scherm blijft aan",
            ScreenStaysOnAfterTouch => "Scherm blijft aan zodra je het aanraakt",
            PauseClock => "Klok pauzeren",
            ResumeClock => "Klok hervatten",
            ResetClock => "Klok resetten",
            Players => "Spelers",
            Tokens => "Tokens",
            TokenModeInApp => "In de app",
            TokenModePhysical => "Fysiek",
            BaseArt => "Base-afbeeldingen",
            Off => "Uit",
            On => "Aan",
            Seats => "Plaatsen",
            TurnPanel => "Paneel draaien",
            Change => "Wijzig",
            PickFirstPlayer => "Kies startspeler",
            NextRound => "Volgende ronde",
            NewGame => "Nieuw spel",
            BlastClaimed => "Blast: +1 schade op alle andere bases",
            NewGameStarted => "Nieuw spel: alle bases weer op 0 schade",
            BasesUnreachable => "SWUAPI niet bereikbaar, opgeslagen bases worden gebruikt",
            TapToClose => "Tik om te sluiten",
            Heads => "Kop",
            Tails => "Munt",
            ChooseBase => "Kies base",
            Close => "Sluiten",
            SearchBases => "Bases zoeken",
            SearchPlaceholder => "Naam, planeet of HP",
            AllSets => "Alle sets",
            AllAspects => "Alle aspecten",
            NoAspect => "Geen aspect",
            NoBaseFound => "Geen base gevonden voor deze zoekopdracht.",
            RefreshBases => "Bases verversen",
            AddCustomBase => "Eigen base toevoegen (afbeelding of link)",
            CustomBase => "Eigen base",
            ImageLink => "Afbeeldingslink",
            UseLink => "Link gebruiken",
            ChooseImage => "Afbeelding kiezen",
            Language => "Taal",
            BackHome => "Terug naar SWU Arnhem",
        },
    }
}

pub fn round_label(locale: Locale, round: u32) -> String {
    match locale {
        Locale::En => format!("Round {round}"),
        Locale::Nl => format!("Ronde {round}"),
    }
}

pub fn average_per_round(locale: Locale, time: &str) -> String {
    match locale {
        Locale::En => format!("Avg {time} per round"),
        Locale::Nl => format!("Gem. {time} per ronde"),
    }
}

pub fn player_label(locale: Locale, number: usize) -> String {
    match locale {
        Locale::En => format!("Player {number}"),
        Locale::Nl => format!("Speler {number}"),
    }
}

pub fn regroup_started(locale: Locale, round: u32) -> String {
    match locale {
        Locale::En => format!("Regroup — round {round}"),
        Locale::Nl => format!("Regroup — ronde {round}"),
    }
}

pub fn first_player_picked(locale: Locale, number: usize, base: &str) -> String {
    match locale {
        Locale::En => format!("Player {number} ({base}) goes first — tap to continue"),
        Locale::Nl => format!("Speler {number} ({base}) begint — tik om verder te gaan"),
    }
}

pub fn bases_loaded(locale: Locale, count: usize) -> String {
    match locale {
        Locale::En => format!("{count} bases loaded"),
        Locale::Nl => format!("{count} bases geladen"),
    }
}

pub fn current_base(locale: Locale, number: usize, base: &str) -> String {
    match locale {
        Locale::En => format!("Player {number} · now {base}"),
        Locale::Nl => format!("Speler {number} · nu {base}"),
    }
}

pub fn dice_count(locale: Locale, count: usize) -> String {
    match (locale, count) {
        (Locale::En, 1) => "1 die".to_string(),
        (Locale::En, _) => format!("{count} dice"),
        (Locale::Nl, 1) => "1 dobbelsteen".to_string(),
        (Locale::Nl, _) => format!("{count} dobbelstenen"),
    }
}

pub fn coin_result(locale: Locale, is_heads: bool) -> String {
    let face = t(locale, if is_heads { Msg::Heads } else { Msg::Tails });
    match locale {
        Locale::En => format!("Coin flip: {face}"),
        Locale::Nl => format!("Muntworp: {face}"),
    }
}
