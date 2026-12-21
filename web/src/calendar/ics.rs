//! Calendar files (iCalendar) in the same shape as the old calendar's, so an import repeats nothing a player
//! already imported: the same UIDs, floating local times and all-day dates.

use super::schedule::Event;
use super::text;
use crate::i18n::Locale;

fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            ';' | ',' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

fn compact(day: super::schedule::Day) -> String {
    day.to_string().replace('-', "")
}

/// `stamp` is the moment the file is made, in UTC as `YYYYMMDDTHHMMSSZ`.
fn event_lines(event: &Event, locale: Locale, stamp: &str) -> String {
    let date = compact(event.day);
    let timing = match event.timing() {
        Some((start, end)) => format!(
            "DTSTART:{date}T{}00\r\nDTEND:{date}T{}00",
            start.replace(':', ""),
            end.replace(':', "")
        ),
        None => format!(
            "DTSTART;VALUE=DATE:{date}\r\nDTEND;VALUE=DATE:{}",
            compact(event.day.add_days(1))
        ),
    };
    let url = Some(event.website())
        .filter(|url| !url.is_empty())
        .map(|url| format!("\r\nURL:{url}"))
        .unwrap_or_default();
    let venue = event.venue_info();
    let location = if venue.address.is_empty() {
        venue.name
    } else {
        format!("{}, {}", venue.name, venue.address)
    };
    format!(
        "BEGIN:VEVENT\r\nUID:{}@holotable\r\nDTSTAMP:{stamp}\r\n{timing}\r\nSUMMARY:{}\r\nLOCATION:{}\r\nDESCRIPTION:{}{url}\r\nEND:VEVENT",
        event.id,
        escape(text::title(locale, event)),
        escape(&location),
        escape(&text::description(locale, event)),
    )
}

pub fn calendar(events: &[Event], name: &str, locale: Locale, stamp: &str) -> String {
    let body = events
        .iter()
        .map(|event| event_lines(event, locale, stamp))
        .collect::<Vec<_>>()
        .join("\r\n");
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//SWU Arnhem//Event Calendar//EN\r\nCALSCALE:GREGORIAN\r\n\
         METHOD:PUBLISH\r\nX-WR-CALNAME:{}\r\n{body}\r\nEND:VCALENDAR\r\n",
        escape(name)
    )
}

/// The file name the old calendar used: the year, plus the date for a single event.
pub fn file_name(year: i32, single: Option<&Event>) -> String {
    match single {
        Some(event) => format!("swu-arnhem-events-{year}-{}.ics", event.day),
        None => format!("swu-arnhem-events-{year}.ics"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::legacy::year_events;
    use super::super::schedule::Day;
    use super::*;

    #[test]
    fn an_evening_event_has_local_times_and_the_old_uid() {
        let events: Vec<Event> = year_events(2026)
            .into_iter()
            .filter(|e| e.day == Day::new(2026, 12, 16))
            .collect();
        let file = calendar(
            &events,
            "SWU Arnhem Events 2026",
            Locale::En,
            "20261213T120000Z",
        );
        assert!(file.starts_with("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n"));
        assert!(file.contains("UID:spelkwartier-2026-12-16@holotable\r\n"));
        assert!(file.contains("DTSTART:20261216T190000\r\nDTEND:20261216T230000\r\n"));
        assert!(file.contains("SUMMARY:Twin Suns Tournament\r\n"));
        assert!(file.contains("URL:https://spelkwartier.nl/\r\n"));
        assert!(file.ends_with("END:VEVENT\r\nEND:VCALENDAR\r\n"));
    }

    #[test]
    fn an_all_day_event_ends_the_next_day_and_text_is_escaped() {
        let regional = year_events(2026)
            .into_iter()
            .find(|e| e.id == "regional-2026-10-31")
            .unwrap();
        let file = calendar(
            std::slice::from_ref(&regional),
            "A; B",
            Locale::En,
            "20261213T120000Z",
        );
        assert!(file.contains("DTSTART;VALUE=DATE:20261031\r\nDTEND;VALUE=DATE:20261101\r\n"));
        assert!(file.contains("X-WR-CALNAME:A\\; B\r\n"));
        assert_eq!(
            file_name(2026, Some(&regional)),
            "swu-arnhem-events-2026-2026-10-31.ics"
        );
        assert_eq!(escape("a,b\nc\\"), "a\\,b\\nc\\\\");
    }
}
