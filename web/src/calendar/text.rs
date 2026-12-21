//! Event titles, descriptions and dates in English and Dutch.

use super::schedule::{Day, Detail, Event, Group, Kind};
use crate::i18n::Locale;

const WEEKDAYS: [[&str; 7]; 2] = [
    [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ],
    [
        "zondag",
        "maandag",
        "dinsdag",
        "woensdag",
        "donderdag",
        "vrijdag",
        "zaterdag",
    ],
];
const MONTHS: [[&str; 12]; 2] = [
    [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    [
        "januari",
        "februari",
        "maart",
        "april",
        "mei",
        "juni",
        "juli",
        "augustus",
        "september",
        "oktober",
        "november",
        "december",
    ],
];

fn index(locale: Locale) -> usize {
    match locale {
        Locale::En => 0,
        Locale::Nl => 1,
    }
}

/// "Wed", "wo": three letters in English, two in Dutch, as each language abbreviates.
pub fn weekday_short(locale: Locale, weekday: u32) -> String {
    let name = WEEKDAYS[index(locale)][weekday as usize];
    let length = if locale == Locale::Nl { 2 } else { 3 };
    name.chars().take(length).collect()
}

pub fn month_short(locale: Locale, month: u32) -> String {
    MONTHS[index(locale)][month as usize - 1]
        .chars()
        .take(3)
        .collect()
}

/// "December 2026", "december 2026".
pub fn month_title(locale: Locale, day: Day) -> String {
    format!(
        "{} {}",
        MONTHS[index(locale)][day.month as usize - 1],
        day.year
    )
}

/// "Wednesday 16 December 2026", "woensdag 16 december 2026".
pub fn long_date(locale: Locale, day: Day) -> String {
    let i = index(locale);
    format!(
        "{} {} {} {}",
        WEEKDAYS[i][day.weekday() as usize],
        day.day,
        MONTHS[i][day.month as usize - 1],
        day.year
    )
}

/// "Wednesday 16 December", without the year.
pub fn day_title(locale: Locale, day: Day) -> String {
    let i = index(locale);
    format!(
        "{} {} {}",
        WEEKDAYS[i][day.weekday() as usize],
        day.day,
        MONTHS[i][day.month as usize - 1]
    )
}

pub fn title(locale: Locale, event: &Event) -> &str {
    if let Some(e) = &event.custom {
        return if locale == Locale::Nl {
            &e.title_nl
        } else {
            &e.title_en
        };
    }
    match (event.detail, locale) {
        (Detail::FreeTwinSuns, Locale::En) => return "Free Twin Suns Tournament",
        (Detail::FreeTwinSuns, Locale::Nl) => return "Gratis Twin Suns-toernooi",
        (Detail::LegacyRelease, Locale::En) => return "Legacy of Skywalker Release",
        (Detail::LegacyRelease, Locale::Nl) => return "Release Legacy of Skywalker",
        (
            Detail::LegacyPrereleaseGamerzParadize | Detail::LegacyPrereleaseSpelkwartier,
            Locale::En,
        ) => return "Legacy of Skywalker Prerelease",
        (
            Detail::LegacyPrereleaseGamerzParadize | Detail::LegacyPrereleaseSpelkwartier,
            Locale::Nl,
        ) => return "Prerelease Legacy of Skywalker",
        _ => {}
    }
    match (event.kind, locale) {
        (Kind::TwinSuns, Locale::En) => "Twin Suns Tournament",
        (Kind::TwinSuns, Locale::Nl) => "Twin Suns-toernooi",
        (Kind::Premier, Locale::En) => "Premier Tournament",
        (Kind::Premier, Locale::Nl) => "Premier-toernooi",
        (Kind::Draft, Locale::En) => "Draft Night",
        (Kind::Draft, Locale::Nl) => "Draftavond",
        (Kind::Regional, Locale::En) => "Utrecht Regional Championship",
        (Kind::Regional, Locale::Nl) => "Regional Championship Utrecht",
        (Kind::Release, Locale::En) => "Unlimited: Icons 2026 Release",
        (Kind::Release, Locale::Nl) => "Release Unlimited: Icons 2026",
        (Kind::Prerelease, _) => "Prerelease",
    }
}

/// A short title for the month grid on a laptop.
pub fn short_title(locale: Locale, kind: Kind) -> &'static str {
    match (kind, locale) {
        (Kind::TwinSuns, _) => "Twin Suns",
        (Kind::Premier, _) => "Premier",
        (Kind::Draft, _) => "Draft",
        (Kind::Regional, _) => "Regional",
        (Kind::Release, _) => "Release",
        (Kind::Prerelease, _) => "Prerelease",
    }
}

pub fn group_label(locale: Locale, group: Group) -> &'static str {
    match (group, locale) {
        (Group::TwinSuns, _) => "Twin Suns",
        (Group::Premier, _) => "Premier",
        (Group::Draft, _) => "Draft",
        (Group::Special, Locale::En) => "Regionals & releases",
        (Group::Special, Locale::Nl) => "Regionals & releases",
    }
}

pub fn kind_label(locale: Locale, kind: Kind) -> &'static str {
    match (kind, locale) {
        (Kind::Regional | Kind::Release | Kind::Prerelease, Locale::En) => "Special event",
        (Kind::Regional | Kind::Release | Kind::Prerelease, Locale::Nl) => "Speciaal evenement",
        (kind, locale) => short_title(locale, kind),
    }
}

/// The description the old calendar gave each event, in either language.
pub fn description(locale: Locale, event: &Event) -> String {
    if let Some(e) = &event.custom {
        return if locale == Locale::Nl {
            e.description_nl.clone()
        } else {
            e.description_en.clone()
        };
    }
    match (event.detail, locale) {
        (Detail::FridayTwinSuns { second }, Locale::En) => {
            format!(
                "{} Friday tournament night at GamerzParadize",
                if second { "Second" } else { "Fourth" }
            )
        }
        (Detail::FridayTwinSuns { second }, Locale::Nl) => {
            format!(
                "Toernooiavond op de {} vrijdag bij GamerzParadize",
                if second { "tweede" } else { "vierde" }
            )
        }
        (Detail::FridayPremier, Locale::En) => "Premier tournament night at GamerzParadize".into(),
        (Detail::FridayPremier, Locale::Nl) => "Premier-toernooiavond bij GamerzParadize".into(),
        (Detail::Wednesday, Locale::En) => match event.kind {
            Kind::TwinSuns => "Wednesday Twin Suns tournament".into(),
            Kind::Draft => "Wednesday draft night".into(),
            _ => "Wednesday Premier tournament".into(),
        },
        (Detail::Wednesday, Locale::Nl) => match event.kind {
            Kind::TwinSuns => "Twin Suns-toernooi op woensdag".into(),
            Kind::Draft => "Draftavond op woensdag".into(),
            _ => "Premier-toernooi op woensdag".into(),
        },
        (Detail::RegionalDay(n), Locale::En) => format!("Utrecht Regional Championship · Day {n}"),
        (Detail::RegionalDay(n), Locale::Nl) => format!("Regional Championship Utrecht · dag {n}"),
        (Detail::IconsRelease, Locale::En) => "Star Wars Unlimited Icons 2026 set release".into(),
        (Detail::IconsRelease, Locale::Nl) => {
            "Release van de Star Wars Unlimited-set Icons 2026".into()
        }
        (Detail::FreeTwinSuns, Locale::En) => {
            "Free entry: a thank-you to the community for collecting the empty cans".into()
        }
        (Detail::FreeTwinSuns, Locale::Nl) => {
            "Gratis deelname: een bedankje aan de community voor het sparen van de lege blikjes"
                .into()
        }
        (Detail::LegacyRelease, Locale::En) => {
            "Star Wars Unlimited Legacy of Skywalker set release".into()
        }
        (Detail::LegacyRelease, Locale::Nl) => {
            "Release van de Star Wars Unlimited-set Legacy of Skywalker".into()
        }
        (Detail::LegacyPrereleaseGamerzParadize, Locale::En) => {
            "Legacy of Skywalker prerelease · registration 18:00, deckbuilding 18:30, tournament 19:00".into()
        }
        (Detail::LegacyPrereleaseGamerzParadize, Locale::Nl) => {
            "Prerelease van Legacy of Skywalker · inschrijven 18:00, decks bouwen 18:30, toernooi 19:00".into()
        }
        (Detail::LegacyPrereleaseSpelkwartier, Locale::En) => {
            "Legacy of Skywalker prerelease · date not confirmed yet".into()
        }
        (Detail::LegacyPrereleaseSpelkwartier, Locale::Nl) => {
            "Prerelease van Legacy of Skywalker · datum nog niet bevestigd".into()
        }
    }
}

/// How the event comes back, for the details.
pub fn repeat(locale: Locale, event: &Event) -> &str {
    if let Some(e) = &event.custom {
        let repeat = if locale == Locale::Nl {
            &e.repeat_nl
        } else {
            &e.repeat_en
        };
        return if repeat.is_empty() {
            locale.pick("Once", "Eenmalig")
        } else {
            repeat
        };
    }
    match (event.detail, locale) {
        (Detail::FridayTwinSuns { .. }, Locale::En) => {
            "Every second and fourth Friday of the month"
        }
        (Detail::FridayTwinSuns { .. }, Locale::Nl) => "Elke tweede en vierde vrijdag van de maand",
        (Detail::FridayPremier, Locale::En) => "The other Fridays of the month",
        (Detail::FridayPremier, Locale::Nl) => "De andere vrijdagen van de maand",
        (Detail::Wednesday, Locale::En) => "Wednesdays rotate: Premier, Twin Suns, Premier, Draft",
        (Detail::Wednesday, Locale::Nl) => {
            "Woensdagen wisselen: Premier, Twin Suns, Premier, Draft"
        }
        (Detail::RegionalDay(_), Locale::En) => "Three days, 30 October to 1 November",
        (Detail::RegionalDay(_), Locale::Nl) => "Drie dagen, 30 oktober tot en met 1 november",
        (
            Detail::IconsRelease
            | Detail::FreeTwinSuns
            | Detail::LegacyRelease
            | Detail::LegacyPrereleaseGamerzParadize
            | Detail::LegacyPrereleaseSpelkwartier,
            Locale::En,
        ) => "Once",
        (
            Detail::IconsRelease
            | Detail::FreeTwinSuns
            | Detail::LegacyRelease
            | Detail::LegacyPrereleaseGamerzParadize
            | Detail::LegacyPrereleaseSpelkwartier,
            Locale::Nl,
        ) => "Eenmalig",
    }
}

/// "19:00–23:00" or "All day".
pub fn time(locale: Locale, event: &Event) -> String {
    match event.timing() {
        Some((start, end)) => format!("{start}–{end}"),
        None => locale.pick("All day", "Hele dag").into(),
    }
}

pub fn relative(locale: Locale, days: i64) -> String {
    match (days, locale) {
        (0, Locale::En) => "today".into(),
        (0, Locale::Nl) => "vandaag".into(),
        (1, Locale::En) => "tomorrow".into(),
        (1, Locale::Nl) => "morgen".into(),
        (n, Locale::En) => format!("in {n} days"),
        (n, Locale::Nl) => format!("over {n} dagen"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_read_naturally_in_both_languages() {
        let day = Day::new(2026, 12, 16);
        assert_eq!(long_date(Locale::En, day), "Wednesday 16 December 2026");
        assert_eq!(long_date(Locale::Nl, day), "woensdag 16 december 2026");
        assert_eq!(weekday_short(Locale::En, 3), "Wed");
        assert_eq!(weekday_short(Locale::Nl, 3), "wo");
        assert_eq!(month_short(Locale::Nl, 3), "maa");
    }
}
