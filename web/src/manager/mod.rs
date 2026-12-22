//! The tournament manager: a step-by-step wizard (setup, each round, final results) with the standings of every
//! player one tap away, made for running a game night from a phone.

mod checkin;
mod menu;
mod persistence;
mod players_api;
mod results;
mod round;
mod setup;
mod standings;
pub mod tournament;

use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::time::Duration;

use crate::app_bar::{App, AppBar};
use crate::i18n::Locale;
use crate::motion::Presence;
use persistence::Settings;
use players_api::{ApiError, RecordError, SavedPlayer};
use tournament::{AddPlayerError, Tournament};

const TOAST_ON_SCREEN: Duration = Duration::from_millis(2800);
pub(crate) const DEMO_PLAYERS: [&str; 12] = [
    "Ahsoka",
    "Boba Fett",
    "Cassian",
    "Din Djarin",
    "Ezra",
    "Hera",
    "Jyn Erso",
    "Kanan",
    "Leia",
    "Luke",
    "Moff Gideon",
    "Sabine",
];

/// What the wizard shows: the setup, one round (by index), or the final results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Setup,
    Round(usize),
    Final,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedStatus {
    Loading,
    Online,
    Offline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    None,
    Standings,
    Menu,
    /// The check-in list, a sheet on a phone (beside the setup on a laptop it is always there).
    CheckIn,
}

#[derive(Clone, Copy)]
pub struct Manager {
    pub tournament: RwSignal<Tournament>,
    pub settings: RwSignal<Settings>,
    /// A step the organiser went back to; `None` follows the tournament.
    pub viewing: RwSignal<Option<Step>>,
    pub saved_players: RwSignal<Vec<SavedPlayer>>,
    pub saved_status: RwSignal<SavedStatus>,
    pub sheet: RwSignal<Sheet>,
    pub toast: RwSignal<Option<(u32, String)>>,
    next_toast: StoredValue<u32>,
    /// Whether pending tournaments are being sent to the player database right now.
    sending: StoredValue<bool>,
}

fn random_below(limit: usize) -> usize {
    ((js_sys::Math::random() * limit as f64) as usize).min(limit.saturating_sub(1))
}

fn new_session_id() -> String {
    format!(
        "HT-{}-{}-{}",
        js_sys::Date::now() as u64,
        random_below(1_000_000_000),
        random_below(1_000_000_000)
    )
}

/// Today on this device, `YYYY-MM-DD`: the day a tournament counts for, even when it runs past midnight.
fn today() -> String {
    let now = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        now.get_full_year(),
        now.get_month() + 1,
        now.get_date()
    )
}

fn confirm(question: &str) -> bool {
    window().confirm_with_message(question).unwrap_or(false)
}

impl Manager {
    pub fn locale(&self) -> Locale {
        self.settings.with(|s| s.locale)
    }

    pub fn pick(&self, en: &'static str, nl: &'static str) -> &'static str {
        self.locale().pick(en, nl)
    }

    pub fn current_step(&self) -> Step {
        self.tournament.with(|t| {
            if !t.has_started() {
                Step::Setup
            } else if t.is_finished() {
                Step::Final
            } else {
                Step::Round(t.rounds.len() - 1)
            }
        })
    }

    /// The step on screen: one the organiser went back to, while it still exists, else the current one.
    pub fn shown_step(&self) -> Step {
        let current = self.current_step();
        match self.viewing.get() {
            Some(Step::Round(index)) if self.tournament.with(|t| index < t.rounds.len()) => {
                Step::Round(index)
            }
            Some(Step::Setup) => Step::Setup,
            _ => current,
        }
    }

    pub fn show_toast(&self, text: String) {
        let id = self.next_toast.get_value() + 1;
        self.next_toast.set_value(id);
        self.toast.set(Some((id, text)));
        let toast = self.toast;
        set_timeout(
            move || {
                if toast.with_untracked(|t| t.as_ref().is_some_and(|(shown, _)| *shown == id)) {
                    toast.set(None);
                }
            },
            TOAST_ON_SCREEN,
        );
    }

    pub fn start(&self) {
        let mut started = false;
        self.tournament
            .update(|t| started = t.start(&mut random_below));
        if started {
            self.viewing.set(None);
            self.sheet.set(Sheet::None);
            self.tournament.update(|t| {
                t.day = today();
                t.started_at = js_sys::Date::new_0().to_iso_string().into();
            });
            self.record_played();
        }
    }

    /// Counts the tournament that just started for its players: on this device straight away, in the player
    /// database as soon as there is a connection.
    fn record_played(&self) {
        // Demo players are never counted; real players checked in next to them are.
        let names: Vec<String> = self.tournament.with_untracked(|t| {
            t.players
                .iter()
                .filter(|name| !(t.demo && DEMO_PLAYERS.contains(&name.as_str())))
                .cloned()
                .collect()
        });
        if names.is_empty() {
            return;
        }
        let day = today();
        self.saved_players
            .update(|saved| players_api::apply_played(saved, &names, &day));
        self.saved_players
            .with_untracked(|saved| persistence::save_saved_players(saved));
        let mut pending = persistence::load_pending_played();
        pending.push(persistence::PendingPlayed { day, names });
        persistence::save_pending_played(&pending);
        self.send_pending_played();
    }

    /// Sends the tournaments waiting to be counted, oldest first; stops at the first that can't be sent.
    /// One sender at a time in this tab, so a report is not sent twice at once.
    pub fn send_pending_played(&self) {
        if self.sending.get_value() {
            return;
        }
        self.sending.set_value(true);
        let this = *self;
        spawn_local(async move {
            while let Some(next) = persistence::load_pending_played().into_iter().next() {
                let done = match players_api::record_played(&next.day, &next.names).await {
                    Ok(()) => {
                        this.saved_status.set(SavedStatus::Online);
                        true
                    }
                    Err(RecordError::Rejected) => {
                        // Sending it again won't help, and it would hold up every later report.
                        leptos::logging::warn!(
                            "The tournament of {} was refused; dropped",
                            next.day
                        );
                        true
                    }
                    Err(RecordError::Offline) => {
                        this.saved_status.set(SavedStatus::Offline);
                        false
                    }
                    Err(RecordError::Retry) => false,
                };
                if !done {
                    break;
                }
                let mut pending = persistence::load_pending_played();
                if let Some(index) = pending.iter().position(|p| *p == next) {
                    pending.remove(index);
                }
                persistence::save_pending_played(&pending);
            }
            let mut archived = false;
            while let Some(next) = persistence::load_archives().into_iter().next() {
                match players_api::archive(&next).await {
                    Ok(()) => {
                        persistence::acknowledge_archive(&next);
                        archived = true;
                    }
                    Err(_) => {
                        this.show_toast(this.pick("Tournament save pending. Reconnect and reopen the manager to retry.", "Toernooi wacht op opslaan. Open de manager opnieuw met internet.").into());
                        break;
                    }
                }
            }
            this.sending.set_value(false);
            if archived {
                this.load_saved_players();
            }
        });
    }

    /// Checks a player in, or out again.
    pub fn toggle_player(&self, name: &str) {
        if self.tournament.with_untracked(|t| t.has_player(name)) {
            self.tournament.update(|t| t.remove_player(name));
        } else {
            self.add_saved_player(name);
        }
    }

    pub fn lock_open_round(&self) {
        let mut locked = false;
        self.tournament
            .update(|t| locked = t.lock_open_round(&mut random_below));
        if !locked {
            return;
        }
        self.viewing.set(None);
        let message = match self.current_step() {
            Step::Final => self
                .pick("Tournament complete", "Toernooi klaar")
                .to_string(),
            Step::Round(index) => match self.locale() {
                Locale::En => format!("Round {} is seated", index + 1),
                Locale::Nl => format!("Ronde {} staat klaar", index + 1),
            },
            Step::Setup => return,
        };
        self.show_toast(message);
    }

    fn add_error_message(&self, error: AddPlayerError, name: &str) -> Option<String> {
        match error {
            AddPlayerError::Empty => None,
            AddPlayerError::Duplicate => Some(match self.locale() {
                Locale::En => format!("{name} is already playing"),
                Locale::Nl => format!("{name} speelt al mee"),
            }),
            AddPlayerError::Started => Some(
                self.pick(
                    "Players are locked once round 1 starts",
                    "Spelers liggen vast zodra ronde 1 begint",
                )
                .to_string(),
            ),
        }
    }

    /// A saved player joins the tournament straight away.
    pub fn add_saved_player(&self, name: &str) {
        let mut result = Ok(String::new());
        self.tournament.update(|t| result = t.add_player(name));
        if let Err(error) = result
            && let Some(message) = self.add_error_message(error, name)
        {
            self.show_toast(message);
        }
    }

    /// A typed name is saved in the player database first, as in the old manager; offline it is kept on this
    /// device.
    pub fn add_typed_player(&self, raw: &str, on_added: impl Fn() + 'static) {
        let name = tournament::clean_name(raw);
        let check = self.tournament.with_untracked(|t| {
            if name.is_empty() {
                Err(AddPlayerError::Empty)
            } else if t.has_started() {
                Err(AddPlayerError::Started)
            } else if t.has_player(&name) {
                Err(AddPlayerError::Duplicate)
            } else {
                Ok(())
            }
        });
        if let Err(error) = check {
            if let Some(message) = self.add_error_message(error, &name) {
                self.show_toast(message);
            }
            return;
        }
        let this = *self;
        spawn_local(async move {
            let stored = match players_api::save(&name).await {
                Ok(stored) => {
                    this.saved_status.set(SavedStatus::Online);
                    stored
                }
                Err(ApiError::Offline) => {
                    this.saved_status.set(SavedStatus::Offline);
                    this.show_toast(match this.locale() {
                        Locale::En => format!("Offline: {name} saved on this device"),
                        Locale::Nl => format!("Offline: {name} bewaard op dit apparaat"),
                    });
                    name.clone()
                }
                Err(ApiError::Server(message)) => {
                    let fallback =
                        this.pick("Couldn't save the player", "Speler opslaan lukte niet");
                    this.show_toast(message.unwrap_or_else(|| fallback.to_string()));
                    return;
                }
            };
            this.remember_saved_player(&stored);
            this.add_saved_player(&stored);
            on_added();
        });
    }

    fn remember_saved_player(&self, name: &str) {
        self.saved_players.update(|saved| {
            if !saved
                .iter()
                .any(|p| p.name.to_lowercase() == name.to_lowercase())
            {
                saved.push(SavedPlayer::new(name.to_string()));
                saved.sort_by_key(|p| p.name.to_lowercase());
            }
        });
        self.saved_players
            .with_untracked(|saved| persistence::save_saved_players(saved));
    }

    pub fn delete_saved_player(&self, name: String) {
        let question = match self.locale() {
            Locale::En => format!("Delete {name} from the player database?"),
            Locale::Nl => format!("{name} uit de spelersdatabase verwijderen?"),
        };
        if !confirm(&question) {
            return;
        }
        let this = *self;
        spawn_local(async move {
            let message = match players_api::delete(&name).await {
                Ok(()) => match this.locale() {
                    Locale::En => format!("{name} removed from the player database"),
                    Locale::Nl => format!("{name} uit de spelersdatabase verwijderd"),
                },
                Err(ApiError::Offline) => {
                    this.saved_status.set(SavedStatus::Offline);
                    match this.locale() {
                        Locale::En => format!("Offline: {name} removed from this device"),
                        Locale::Nl => format!("Offline: {name} van dit apparaat verwijderd"),
                    }
                }
                Err(ApiError::Server(message)) => {
                    let fallback = this.pick(
                        "Couldn't delete the player",
                        "Speler verwijderen lukte niet",
                    );
                    this.show_toast(message.unwrap_or_else(|| fallback.to_string()));
                    return;
                }
            };
            this.saved_players
                .update(|saved| saved.retain(|p| p.name != name));
            this.saved_players
                .with_untracked(|saved| persistence::save_saved_players(saved));
            this.show_toast(message);
        });
    }

    pub fn load_saved_players(&self) {
        let this = *self;
        spawn_local(async move {
            match players_api::list().await {
                Ok(mut players) => {
                    // Tournaments not counted in the database yet still count here.
                    for pending in persistence::load_pending_played() {
                        players_api::apply_played(&mut players, &pending.names, &pending.day);
                    }
                    persistence::save_saved_players(&players);
                    this.saved_players.set(players);
                    this.saved_status.set(SavedStatus::Online);
                }
                Err(_) => this.saved_status.set(SavedStatus::Offline),
            }
        });
    }

    pub fn load_demo_players(&self) {
        self.tournament.update(|t| {
            if !t.has_started() {
                t.players = DEMO_PLAYERS.iter().map(|name| name.to_string()).collect();
                t.demo = true;
            }
        });
        self.sheet.set(Sheet::None);
    }

    pub fn new_tournament(&self, ask_first: bool) {
        let question = self.pick(
            "Start a new tournament? Rounds, scores and check-ins are cleared.",
            "Nieuw toernooi beginnen? Rondes, scores en aanmeldingen worden gewist.",
        );
        if ask_first && !confirm(question) {
            return;
        }
        self.tournament
            .update(|t| *t = t.next_tournament(new_session_id()));
        self.viewing.set(None);
        self.sheet.set(Sheet::None);
    }

    pub fn reset_everything(&self) {
        let question = self.pick(
            "Clear the players, rounds and scores?",
            "Spelers, rondes en scores wissen?",
        );
        if !confirm(question) {
            return;
        }
        self.tournament.set(Tournament::new(new_session_id()));
        self.viewing.set(None);
        self.sheet.set(Sheet::None);
    }
}

#[component]
pub fn ManagerPage() -> impl IntoView {
    let browser_language = window().navigator().language();
    let mut tournament =
        persistence::load_tournament().unwrap_or_else(|| Tournament::new(new_session_id()));
    // Older browser sessions have no reliable tournament date. Keep their results locally;
    // automatic shared history starts with tournaments created by this version.
    // A session carried over from the old manager may be waiting for its next round.
    tournament.continue_play(&mut random_below);
    let state = Manager {
        tournament: RwSignal::new(tournament),
        settings: RwSignal::new(persistence::load_settings(browser_language)),
        viewing: RwSignal::new(None),
        saved_players: RwSignal::new(persistence::load_saved_players()),
        saved_status: RwSignal::new(SavedStatus::Loading),
        sheet: RwSignal::new(Sheet::None),
        toast: RwSignal::new(None),
        next_toast: StoredValue::new(0),
        sending: StoredValue::new(false),
    };
    provide_context(state);

    Effect::new(move |_| {
        state.tournament.with(|t| {
            persistence::save_tournament(t);
            persistence::queue_archive(t);
        });
        state.send_pending_played();
    });
    Effect::new(move |_| {
        let settings = state.settings.get();
        persistence::save_settings(&settings);
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", settings.locale.code());
        }
    });
    state.load_saved_players();
    state.send_pending_played();
    // Back online: count the tournaments that started without a connection.
    let online = window_event_listener(ev::online, move |_| {
        state.send_pending_played();
        state.load_saved_players();
    });
    on_cleanup(move || online.remove());

    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" && state.sheet.get_untracked() != Sheet::None {
            state.sheet.set(Sheet::None);
        }
    });
    on_cleanup(move || escape.remove());

    // Another tab saved the tournament: follow it, so tabs don't overwrite each other.
    let storage = window_event_listener(ev::storage, move |event| {
        if let Some(tournament) =
            persistence::tournament_from_storage_event(event.key(), event.new_value())
        {
            state.tournament.set(tournament);
        }
    });
    on_cleanup(move || storage.remove());

    // The step on screen changes only when the step does, not on every score tap, so a step's own state (such as a
    // half-typed name) survives changes to the tournament.
    let step = Memo::new(move |_| state.shown_step());
    // Which way the last step change went, so the new step slides in from that side.
    let direction = Memo::new(move |last: Option<&(usize, &'static str)>| {
        let index = step_index(
            step.get(),
            state.tournament.with_untracked(|t| t.round_count as usize),
        );
        let direction = match last {
            Some(&(previous, _)) if index < previous => "back",
            Some(&(previous, direction)) if index == previous => direction,
            _ => "forward",
        };
        (index, direction)
    });
    let heading = move || match step.get() {
        Step::Setup => state.pick("Set up", "Opzetten").to_string(),
        Step::Final => state.pick("Results", "Uitslag").to_string(),
        Step::Round(index) => {
            let count = state.tournament.with(|t| t.round_count);
            match state.locale() {
                Locale::En => format!("Round {} of {count}", index + 1),
                Locale::Nl => format!("Ronde {} van {count}", index + 1),
            }
        }
    };
    let session = move || {
        let id = state.tournament.with(|t| t.session_id.clone());
        let short_id = format!("HT-{}", id.rsplit('-').next().unwrap_or(&id));
        format!("{} · {short_id}", state.pick("Tournament", "Toernooi"))
    };

    view! {
        <div class="app">
            <AppBar active=App::Manager locale=Signal::derive(move || state.locale()) on_locale_change=move |locale| state.settings.update(|settings| settings.locale = locale) />
            <header class="top">
                <div class="top__row">
                    <div class="top__titles">
                        <span class="label">{session}</span>
                        <h1 class="top__heading">{heading}</h1>
                    </div>
                    <button
                        class="icon-button"
                        aria-label=move || state.pick("Tournament menu", "Toernooimenu")
                        on:click=move |_| state.sheet.set(Sheet::Menu)
                    >
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                            <path d="M4 7h16M4 12h16M4 17h16"></path>
                        </svg>
                    </button>
                </div>
                <StepRail />
            </header>

            // During setup a laptop shows the check-in list where the standings would be: they are empty then.
            <div class="body" class:body--setup=move || step.get() == Step::Setup>
                <main class="main" data-direction=move || direction.get().1>
                    {move || match step.get() {
                        Step::Setup => view! { <setup::SetupView /> }.into_any(),
                        Step::Round(index) => view! { <round::RoundView index=index /> }.into_any(),
                        Step::Final => view! { <results::ResultsView /> }.into_any(),
                    }}
                </main>
                <aside class="aside" aria-label=move || state.pick("Standings", "Stand")>
                    <standings::StandingsPanel />
                </aside>
            </div>

            <footer class="bottom">
                <PrimaryAction />
                <button
                    class="standings-bar"
                    aria-expanded=move || (state.sheet.get() == Sheet::Standings).to_string()
                    on:click=move |_| state.sheet.set(Sheet::Standings)
                >
                    <span class="label">{move || state.pick("Standings", "Stand")}</span>
                    <span class="standings-bar__top">{standings::top_line}</span>
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" aria-hidden="true">
                        <path d="M6 15l6-6 6 6"></path>
                    </svg>
                </button>
            </footer>

            <Presence when=Signal::derive(move || state.sheet.get() == Sheet::Standings)>
                <div class="backdrop backdrop--standings" on:click=move |_| state.sheet.set(Sheet::None)></div>
                <section
                    class="sheet sheet--standings"
                    role="dialog"
                    aria-modal="true"
                    aria-label=move || state.pick("Standings", "Stand")
                >
                    <div class="sheet__grabber"></div>
                    <standings::StandingsPanel closable=true />
                </section>
            </Presence>
            <Presence when=Signal::derive(move || state.sheet.get() == Sheet::Menu)>
                <menu::MenuSheet />
            </Presence>
            // Always mounted: screen readers announce a change in a live region, not a region added with its text.
            <div class="toast" class:toast--shown=move || state.toast.with(Option::is_some) role="status">
                {move || state.toast.get().map(|(_, text)| text)}
            </div>
        </div>
    }
}

#[component]
fn StepRail() -> impl IntoView {
    let state = expect_context::<Manager>();
    let steps = move || {
        let round_count = state.tournament.with(|t| t.round_count as usize);
        let current = step_index(state.current_step(), round_count);
        let shown = step_index(state.shown_step(), round_count);
        (0..=round_count + 1)
            .map(|index| {
                (
                    index,
                    round_count,
                    index <= current,
                    index < current,
                    index == shown,
                )
            })
            .collect::<Vec<_>>()
    };
    view! {
        <nav class="rail" aria-label=move || state.pick("Tournament steps", "Toernooistappen")>
            <For
                each=steps
                key=|step| *step
                children=move |(index, round_count, is_reachable, is_done, is_shown)| {
                    let step = match index {
                        0 => Step::Setup,
                        i if i == round_count + 1 => Step::Final,
                        i => Step::Round(i - 1),
                    };
                    // Closures, so the chips follow a language switch.
                    let label = move || match step {
                        Step::Setup => state.pick("Setup", "Opzet").to_string(),
                        Step::Final => state.pick("Final", "Finale").to_string(),
                        Step::Round(i) => format!("R{}", i + 1),
                    };
                    let full = move || {
                        let name = match step {
                            Step::Setup => state.pick("Setup", "Opzet").to_string(),
                            Step::Final => state.pick("Final results", "Uitslag").to_string(),
                            Step::Round(i) => format!("{} {}", state.pick("Round", "Ronde"), i + 1),
                        };
                        name + if is_done { state.pick(", done", ", klaar") } else { "" }
                    };
                    view! {
                        <button
                            class="rail__step"
                            class:rail__step--shown=is_shown
                            class:rail__step--done=is_done && !is_shown
                            disabled=!is_reachable
                            aria-current=if is_shown { "step" } else { "false" }
                            aria-label=full
                            on:click=move |_| state.viewing.set(Some(step))
                        >
                            {label}
                        </button>
                    }
                }
            />
        </nav>
    }
}

fn step_index(step: Step, round_count: usize) -> usize {
    match step {
        Step::Setup => 0,
        Step::Round(index) => index + 1,
        Step::Final => round_count + 1,
    }
}

/// The one big button of each step, with a line on what it does or what is missing.
#[component]
fn PrimaryAction() -> impl IntoView {
    let state = expect_context::<Manager>();
    let action = move || {
        let current = state.current_step();
        let shown = state.shown_step();
        let back_label = || match current {
            Step::Final => state
                .pick("Back to the results", "Terug naar de uitslag")
                .to_string(),
            Step::Round(i) => match state.locale() {
                Locale::En => format!("Back to round {}", i + 1),
                Locale::Nl => format!("Terug naar ronde {}", i + 1),
            },
            Step::Setup => String::new(),
        };
        state.tournament.with(|t| match (shown, current) {
            (Step::Setup, Step::Setup) => {
                let enough = t.can_start();
                let sub = match enough {
                    true => state.pick(
                        "Players and rounds lock when round 1 starts",
                        "Spelers en rondes liggen vast zodra ronde 1 begint",
                    ),
                    false => state.pick("Add at least 3 players", "Voeg minstens 3 spelers toe"),
                };
                (
                    state.pick("Start round 1", "Start ronde 1").to_string(),
                    sub.to_string(),
                    !enough,
                    Action::Start,
                )
            }
            (Step::Round(i), Step::Round(open)) if i == open => {
                let missing = t.rounds[i].missing_scores();
                let is_last = i as u32 + 1 >= t.round_count;
                let label = match (is_last, state.locale()) {
                    (true, _) => state
                        .pick(
                            "Lock last round and finish",
                            "Laatste ronde vastzetten en afronden",
                        )
                        .to_string(),
                    (false, Locale::En) => format!("Lock round {}", i + 1),
                    (false, Locale::Nl) => format!("Ronde {} vastzetten", i + 1),
                };
                let sub = match (missing, is_last, state.locale()) {
                    (0, true, _) => state
                        .pick(
                            "Then the podium and boosters",
                            "Daarna het podium en de boosters",
                        )
                        .to_string(),
                    (0, false, Locale::En) => format!("Then round {} is seated by points", i + 2),
                    (0, false, Locale::Nl) => {
                        format!("Daarna wordt ronde {} op punten ingedeeld", i + 2)
                    }
                    (1, _, Locale::En) => "1 score missing".to_string(),
                    (1, _, Locale::Nl) => "Nog 1 score".to_string(),
                    (n, _, Locale::En) => format!("{n} scores missing"),
                    (n, _, Locale::Nl) => format!("Nog {n} scores"),
                };
                (label, sub, missing > 0, Action::Lock)
            }
            (Step::Final, Step::Final) => (
                state.pick("New tournament", "Nieuw toernooi").to_string(),
                state
                    .pick(
                        "Check players in again; scores are cleared",
                        "Spelers opnieuw aanmelden; scores worden gewist",
                    )
                    .to_string(),
                false,
                Action::NewTournament,
            ),
            (Step::Round(i), _) => {
                let sub = match state.locale() {
                    Locale::En => format!("Round {} is locked", i + 1),
                    Locale::Nl => format!("Ronde {} ligt vast", i + 1),
                };
                (back_label(), sub, false, Action::Back)
            }
            _ => (back_label(), String::new(), false, Action::Back),
        })
    };
    view! {
        {move || {
            let (label, sub, disabled, kind) = action();
            let has_sub = !sub.is_empty();
            view! {
                <div class="primary-row">
                    <span class="primary-row__hint">{sub.clone()}</span>
                    <button class="primary" disabled=disabled on:click=move |_| kind.run(state)>
                        <span>{label}</span>
                        <Show when=move || has_sub>
                            <span class="primary__sub">{sub.clone()}</span>
                        </Show>
                    </button>
                </div>
            }
        }}
    }
}

#[derive(Clone, Copy)]
enum Action {
    Start,
    Lock,
    NewTournament,
    Back,
}

impl Action {
    fn run(self, state: Manager) {
        match self {
            Action::Start => state.start(),
            Action::Lock => state.lock_open_round(),
            Action::NewTournament => state.new_tournament(false),
            Action::Back => state.viewing.set(None),
        }
    }
}
