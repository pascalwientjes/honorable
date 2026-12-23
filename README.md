# Twin Suns // SWU Arnhem

Five browser apps for Star Wars: Unlimited game nights: the SWU Arnhem event calendar, tournament manager, life counter, draw calculator and season leaderboard. All use Rust + Leptos compiled to WebAssembly.

## Features

**Tournament manager** (`/manager/`, Rust + Leptos in `web/src/manager/`), a step-by-step wizard made for running a tournament from a phone:

- Setup: choose 1–12 rounds and add players by typing a name or tapping one from the shared player database; a new name is saved there too. At least 3 players; players and rounds lock once round 1 starts.
- One step per round: round 1 is seated at random, later rounds by points with ties in random order. Tables favour four players, then three or five.
- Scores per player: 0–3 at a table of three or four, 0–4 at a table of five. A round locks once every player is scored.
- The standings of every player are one tap away on every step (a column beside the step on a laptop), with rank, rounds played, the last round's points and the total.
- Final step: a podium and the booster split, half the number of players in boosters, split 3 : 2 : 1 over the top three; ties for a prize place are drawn by lot once.
- Earlier steps can be opened again read-only. "New tournament" keeps the players and the number of rounds and clears the scores.
- English and Dutch, saved on the device; works offline and installs as its own app, "Tournament". A running tournament from the old JavaScript manager is carried over on the first visit.

**Life counter** (`/life-counter/`, Rust + Leptos in `web/src/life_counter/`): 2-player Premier and 3–5 player Twin Suns layouts, damage tracking, in-app or physical tokens, base selection, game clock, dice, coin, English and Dutch, and wake lock support. It installs as its own app, "Twin Suns".

**Calendar** (`/`, Rust + Leptos in `web/src/calendar/`): the SWU Arnhem events as an agenda and a month view, with event details, directions, and calendar files (`.ics`) for one event or a year of the kinds of night you pick. Links to the manager and the life counter, English and Dutch, works offline and installs as its own app, "SWU Arnhem".

## Run locally

The apps are built with [Trunk](https://trunkrs.dev): install Rust with the `wasm32-unknown-unknown` target and Trunk. From `web/`:

```bash
trunk serve --open                       # the life counter
trunk serve manager/index.html --open    # the tournament manager
trunk serve calculator/index.html --open # the draw calculator
trunk serve calendar/index.html --open   # the calendar
trunk serve leaderboard/index.html --open # the season leaderboard
cargo test                               # the tests of all apps
```

Offline support is only switched on in release builds. `trunk serve` has no Vercel API: the calendar needs `/api/events` and the manager needs `/api/players`. Use `vercel dev` with the built site and database environment variables to test shared players, tournaments, live standings and calendar data. The manager has no demo-player loader or player-administration menu. Calendar years already fetched from the API are available offline; a first visit requires a connection.

`bash scripts/vercel-build.sh` builds the whole site into `dist/`, as Vercel does.

## Use on a phone

Deploy the site over HTTPS, open an app on the phone, and choose **Add to Home Screen** or **Install app** in the browser menu. Each app has its own service worker: after the first visit with a connection it opens without one. Running tournaments are kept in browser storage. New non-demo tournaments are also saved to the shared database at the start and after scoring; offline snapshots are queued on the device until the manager reconnects. The shared player database needs a connection; names added offline are kept on that device.

## Deploy on Vercel

1. Import this repository into Vercel.
2. In Vercel, open **Marketplace / Storage**, select the Neon database `neon-charcoal-castle`, and connect it to this project. If it is not connected yet, install Neon and select that existing database.
3. In **Settings → Environment Variables**, confirm that the connection string is available as `DATABASE_URL` for **Production**, **Preview**, and **Development**. `POSTGRES_URL`, `POSTGRES_DATABASE_URL`, and `POSTGRESS_DATABASE_URL` are also supported.
4. Push to Git. Vercel installs the Node dependencies, deploys the functions in `api/`, and runs `scripts/vercel-build.sh` (set in `vercel.json`). That script installs Rust and Trunk, builds the calendar into `dist/`, the life counter into `dist/life-counter/`, the manager into `dist/manager/`, the calculator into `dist/calculator/` and the leaderboard into `dist/leaderboard/`. `vercel.json` redirects the old `/life-counter.html` and `/manager.html` to the new apps.
5. Open the manager and add a player. The function creates its `players` table automatically on first use.

Do not commit the real connection string. For local development, copy `.env.example` to `.env.local` and fill in the pooled Neon connection string. Vercel environment-variable changes apply to new deployments, so redeploy after changing them.

The tournament manager’s player database is intentionally public: anyone who can open the app can read or add names. Deleting shared players is available only in the authenticated admin; the public `/api/players` endpoint accepts GET and POST and rejects DELETE. The admin overview and editing endpoint require the admin login and two-factor verification.

## Project structure

| File | Purpose |
| --- | --- |
| `web/` | The Rust crate with five apps: `src/calendar/`, `src/life_counter/`, `src/manager/`, `src/calculator.rs`, `src/leaderboard.rs`, and their entry points in `src/bin/`. |
| `web/index.html`, `web/style.css` | Page and styles of the life counter. |
| `web/manager/` | Page, styles and app manifest of the tournament manager. |
| `web/calendar/` | Page, styles and app manifest of the calendar. |
| `web/sw.js` | Service worker template of all apps, filled in by `scripts/write-service-worker.mjs`. |
| `api/players.js`, `api/admin-players.js` | Shared player database and authenticated player administration (Neon Postgres). |
| `admin/` | Calendar and recurring-series administration, deployed at `/swu-beheer/`. |
| `api/events.js`, `api/series.js`, `api/venues.js`, `api/auth/` | Calendar/venue reads, protected date/series/venue writes and admin authentication. |
| `server/` | Database setup, one-time calendar migration, recurrence engine and shared API helpers. |
| `scripts/vercel-build.sh` | Vercel build of the whole site into `dist/`. |
| `vercel.json` | Build settings, redirects from the old pages and service-worker headers. |
| `index.html`, `calendar-page.js`, `styles.css`, `manifest.webmanifest`, `sw.js`, `pwa.js`, `manager.html`, `app.js`, `database-ui.js`, `life-counter.html` | The old JavaScript calendar, manager and life counter, kept for reference; they are not deployed. |

## Technical notes

- The tournament is stored under `twin_suns.manager.tournament.v1` in `localStorage`; the old manager's `holotable-session-v1` is read once and left in place.
- Open tabs follow each other's changes, so two tabs don't overwrite each other.
- Player database reads and additions remain public; player deletion requires the authenticated admin endpoint. Calendar writes require an allowlisted Vercel login and app-level two-factor verification; see Calendar administration below.

## Keeping this document current

`README.md` is part of the application documentation. Update it whenever a feature, workflow, scoring rule, file structure, or setup requirement changes.

## Calendar administration

Open `/swu-beheer/` for the site admin menu with **Dates** and **Venues**. **Dates** shows a Monday-first month calendar, including the existing recurring schedule and cancelled dates. Select an event to edit it, select a day or **New date** to add one. The editor supports English/Dutch titles and descriptions, date, type, venue, times and an HTTPS link. Leave both times empty for all-day events. Cancel a date with its checkbox; clear it to restore the date. Existing events keep their IDs when moved, including across years.

All dates now come from the Neon database. `calendar_series` stores recurring event templates and interval rules; `calendar_events` stores standalone dates and individual occurrence changes/cancellations. Public views and calendar downloads use expanded occurrences from `/api/events?year=2027` (or `?from=YYYY-MM-DD&to=YYYY-MM-DD`, at most 366 days). Cancelled dates are excluded from public reads; `includeCancelled=1` requires a fully authenticated admin. The public app saves complete years it has fetched for offline use and refreshes them on the next page load. It does not regenerate dates from a hardcoded schedule. Dates and series select database-backed venues managed through the Venues menu. Edits use last-save-wins when two admins edit the same record.

### Repeat intervals and editing scope

In the date editor, **Repeat** supports daily, weekly, monthly and yearly frequencies with an interval and an optional inclusive end date. Weekly rules can select several weekdays. Monthly rules support either the same day of the month or selected weekdays in weeks 1–5/the last week (for example second and fourth Fridays). Dates that do not exist are skipped. A weekly rule can restart its cycle each January with a chosen cycle week; four rules repeating every four weeks in cycle weeks 1, 2, 3 and 4 reproduce the Spelkwartier rotation, even after a year with 53 Wednesdays. Times are local to the venue and do not shift when daylight saving time changes.

Select a repeating date and choose **Only this occurrence** to move, edit, cancel or restore it while retaining its original calendar ID. Choose **Entire recurring series** to edit the template, start date, end date or repeat pattern. Existing individual exceptions survive series changes. Cancelling an entire series hides all its dates, including edited occurrences; restoring the series retains individual cancellations. The **Recurring series** list below the month calendar includes cancelled/ended series and series without upcoming dates, so they can always be edited or restored. A standalone event can be converted into a series; its first resulting occurrence retains the original event ID. A recurring occurrence must be edited as an occurrence or its existing series; use **New series** to create an independent repeat pattern.

### Migrate the existing schedule

The first calendar/admin API request automatically applies `calendar-database-v1` in one PostgreSQL transaction, under an advisory lock. It imports seven recurring series, eight standalone special events and six cancelled occurrences. These represent all existing dates, holiday closures and special-event replacements, with the original English/Dutch content, times, links and calendar IDs. Tests compare all 8,456 previously supported events from 2020 through 2100 with the old schedule. The four Wednesday rotation rules reset each January, exactly as the previous calendar did.

Existing admin edits in `calendar_events` take priority: the migration never overwrites them. Where an edit belongs to a recurring date, it receives the series link and its original occurrence date, including edits that moved an event to another year. The migration marker prevents reseeding on later requests or deployments; edited or cancelled series stay as you saved them. Database schema creation permissions are needed for the initial migration. Production credentials are not required at build time.

To apply the same migration ahead of the first request, run `npm install`, configure the database URL in `.env.local` or the environment, then run `npm run calendar:migrate`. This command is safe to repeat and prints counts without credentials. Deployment uses the existing Neon integration and otherwise needs no manual import. Use a separate database for previews. The migration has not run against production merely because the source files have been updated.

The initial dataset lives in `server/calendar-seed.json` and is used only for that one-time migration. The old Rust schedule is frozen in `web/src/calendar/legacy.rs`, excluded from WebAssembly, solely to reproduce/check the migration. It is not a fallback for live views. To deliberately regenerate the migration fixtures before they have been applied, export that frozen schedule with `cargo run --manifest-path web/Cargo.toml --bin calendar_seed -- /tmp/calendar-legacy`, then run `node scripts/build-calendar-migration.mjs /tmp/calendar-legacy`. Do not change an already applied migration; future data migrations need a new version.

### Venues and Google Maps

The **Venues** main-menu item has an overview and a new/edit form for the venue name, address, description, website, public email, public phone and Google Maps location. Enter a full address, place name or latitude/longitude coordinates in **Google Maps location**; leave it empty to use the address. The preview opens the location in Google Maps. The public calendar displays these venue details with linked events, a clickable map location and a **Directions** button. URLs are generated and encoded automatically, using [Google Maps URLs](https://developers.google.com/maps/documentation/urls/get-started), which require no API key. Maps resolves the entered location when opened; this does not perform server-side geocoding or store verified coordinates. Mark online venues to omit maps and directions.

Select a venue in the date editor for a standalone event, recurring series or individual occurrence. Renaming or editing a venue changes its public information on every linked date at the next calendar refresh. Venue contact fields are public; only enter details intended for visitors. An optional event-specific link stays separate from the venue website. Calendar downloads include the venue name and address in `LOCATION`.

The `calendar-venues-v1` migration automatically creates `calendar_venues` and imports GamerzParadize, Spelkwartier, Jaarbeurs and Online with their existing IDs, addresses and links. Existing dates/series/exceptions remain coupled without being rewritten, and subsequent deployments never overwrite venue edits. Public event responses include current `venueDetails` from the same database snapshot as the schedule. Older offline calendar snapshots retain their previous venue information until refreshed online.

Archive a venue through its editor to remove it from new selections; existing dates retain their venue and can still be edited. Clear the archive checkbox to restore it. There is no destructive venue-delete action. Event/series writes check that the selected venue exists and prevent a new assignment to an archived venue. `GET /api/venues` lists active venues; `includeArchived=1` requires an authenticated administrator, as do all writes.

### Configure admin authentication

The admin uses [Sign in with Vercel](https://vercel.com/docs/sign-in-with-vercel), an explicit allowlist of Vercel user IDs, and a **separate authenticator code required by this application**. Vercel's deployment protection alone would restrict the public site and is not the admin's authorization mechanism. The app does not store passwords. If passwords are added in the future, use a managed provider or a password hash such as Argon2id rather than reversible password encryption.

1. Run `npm install`. In the Vercel dashboard create a **Sign in with Vercel** application and generate its client ID and client secret. Register exactly `https://YOUR-DOMAIN/api/auth/callback` as its callback URL. Request `openid` and `profile` scopes. See [Vercel's setup guide](https://vercel.com/docs/sign-in-with-vercel/getting-started).
2. Obtain each administrator's immutable Vercel user ID from their Vercel account/API (the `sub` claim used by Sign in with Vercel), rather than their email, username or team ID.
3. Run `npm run admin:setup-2fa -- USER_ID` locally for each admin. It prints a unique base32 secret and an `otpauth://` URI. Add the manual setup key to that person's authenticator app as a time-based code: SHA-1, six digits, 30 seconds. Deliver keys privately; never commit them or paste them into tickets or public QR-code websites. Keep a recovery copy in a password manager.
4. Add these **server-only** environment variables to the Vercel project:
   - `ADMIN_ORIGIN`: the exact canonical production HTTPS origin, including `www` when the site redirects there, with no trailing slash (for this site: `https://www.swu-arnhem.nl`). Login, callback and writes must use this same origin. Chrome may hide `www` in its address-bar display; focus/copy the full URL to verify it.
   - `VERCEL_APP_CLIENT_ID` and `VERCEL_APP_CLIENT_SECRET`: from step 1.
   - `ADMIN_SESSION_SECRET`: a random secret of at least 32 characters; generate with `openssl rand -hex 32`.
   - `ADMIN_TOTP_SECRETS`: a JSON object mapping allowed user IDs to their individual base32 secrets, e.g. `{"USER_ID":"BASE32_SECRET"}`. An empty map permits no administrators.
   - `DATABASE_URL`: the existing pooled Neon URL (the same aliases as the players API are supported).
5. Redeploy. Open `/swu-beheer/`, sign in with an allowlisted Vercel account, then enter its authenticator code. No one can write events until both steps succeed. Unconfigured authentication fails closed.

Use separate OAuth applications, admin secrets and a separate database for preview deployments; configure their own exact origin/callback. Local authentication requires an HTTPS development origin with these Secure cookies (for example an HTTPS tunnel to `vercel dev` with its exact callback registered). `trunk serve` alone has no API. Do not copy production secrets into a public preview.

OAuth uses PKCE, state and nonce checks, and ID-token signature/issuer/audience validation through `jose`. Login flow cookies expire after ten minutes. Database-backed admin sessions use opaque random cookies with `Secure`, `HttpOnly`, `SameSite=Lax` and the `__Host-` prefix; only token hashes are stored. Sessions are rotated on successful 2FA and expire after eight hours. Mutating API requests require the configured Origin. Authenticator checks use `otpauth`, allow one adjacent time step, reject reused codes and allow five attempts per user per 15-minute window across sessions. Secrets remain in Vercel environment variables, never in the browser or public calendar API. Admin and API routes bypass the service worker and use no-store responses.

To remove access, delete that user's entry from `ADMIN_TOTP_SECRETS` and redeploy. To recover a lost authenticator, provision a new secret with the setup command, replace that user's entry and redeploy. Removing or changing the secret also invalidates their existing sessions after deployment. There is no public enrollment or password-reset endpoint. Database tables are created automatically; the connection needs schema creation permissions on first use. Configure the Vercel firewall for additional request/IP rate limits if desired.

The admin shell lives in `admin/` and is deployed at `/swu-beheer/`; Vercel functions in `api/auth/` handle sign-in, callback, session, 2FA and sign-out. `api/events.js` exposes public occurrence reads and authenticated single-date writes. `api/series.js` exposes authenticated series management; `api/venues.js` provides venue management. `server/recurrence.js` expands database rules, `server/calendar-store.js` handles persistence, and `server/calendar-migration.js` handles the initial import. The build copies the admin shell and builds the five Rust apps; it does not generate schedule files. `npm test` checks validation, access controls, recurrence edge cases and exact migration parity. `cargo test --manifest-path web/Cargo.toml` checks the Rust apps and database-date calendar exports.

### Player administration

Open **Players** in `/swu-beheer/` for a searchable overview of all shared players, their tournament counts and last-played dates. Edit a player to change their name. Attendance counts and last-played dates are calculated from saved, non-deleted tournaments across all seasons; correct attendance through tournament history. Legacy day-only attendance counters are no longer displayed. Renaming retains the same database record and creation date; duplicate names are rejected case-insensitively without merging records. The overview also shows each player’s current season points. Delete asks for confirmation before permanently removing the player profile and participation statistics; shared tournament results retain the saved name and points, with the deleted profile link cleared. Existing tournaments stored in browsers keep their saved names and results. A player added again through the tournament manager creates a new shared profile.

This uses the existing `players` table, with no import or new environment variables. `GET`, `PATCH` and `DELETE /api/admin-players` require a fully verified administrator; mutations also require the configured same-origin header. `server/players-store.js` shares table initialization with the existing public manager API, whose read and add response formats remain compatible. Public deletion is disabled; DELETE requests receive 405 before database access. Concurrent edits use last-save-wins.

### Draw calculator

The **Calculator** tab opens `/calculator/`, a Rust/Leptos hypergeometric calculator that also works offline after its first visit. It reuses the calendar’s shared frame and styling. The shared header’s EN/NL control translates the complete page and remembers the choice across all five apps; first visits use the existing page preference or browser language. Dutch results use decimal commas. The Premier preset uses a 50-card deck, six-card opening hand and three hits. The Twin Suns preset uses an 80-card deck, six-card opening hand and one hit. All fields remain adjustable after selecting a preset; Reset restores the selected preset. Deck sizes from 3 to 10,000 are supported; hand size and hits can range from zero to the deck size. Hits can mean copies of one card or all cards that fill the same role.

Results show the chance of at least one hit, an opening-hand breakdown (zero, exactly one, two or more), and cumulative odds through turn 8. Turn 1 is the opening hand; each subsequent turn adds two cards from the previous regroup, capped at the deck size. Results count cards seen, including cards already played or resourced. Mulligans, searches, extra draws and shuffles are excluded. The build creates a fourth app in `dist/calculator/` with its own service worker.

The shared header is the only language selector. It stores `en` or `nl` in the origin-wide `twin_suns.locale.v1` browser preference, which overrides older per-app language settings. Other open tabs follow changes through storage events. Game state, tournaments and other page settings are retained when switching languages.

### Tournament history and season points

Open **Tournaments** in `/swu-beheer/` to see all shared tournaments, including those in progress. Edit a tournament’s date, completion status, participants and points to correct mistakes. Player selections use stable profile IDs, so renaming a profile retains its results. Removing a participant or correcting their points updates season totals automatically. Saving an admin correction protects that tournament from subsequent manager uploads; for an ongoing tournament, make any further result updates through the admin editor. **Delete tournament** in the editor asks for confirmation before removing the entire tournament and all its player results. The tournament disappears from admin history and the live leaderboard; its season points and leaderboard participation counts no longer contribute. Player profiles are retained. The deletion cannot be undone through the admin. A deletion marker prevents old manager tabs, offline retries and stale admin edits from restoring it. Points are calculated from the remaining tournament results, so every attendee loses exactly that tournament’s contribution; points earned in other tournaments remain. Open manager and leaderboard tabs refresh after admin edits/deletions/resets in the same browser and when the page is brought back into view. Older in-flight requests cannot overwrite newer totals.

New real tournaments are saved from round 1 onward, with totals from locked rounds; completed tournaments contribute to each player’s season points. Demo tournaments are excluded. The manager’s check-in list and the admin Players overview show season points. Totals cover the current calendar year in Europe/Amsterdam, or tournaments started after the most recent season reset if later. **Reset season points** asks for confirmation, then resets everyone’s totals together while preserving tournament history. Tournaments started before the reset remain excluded even if completed or uploaded afterward. A new calendar year starts new totals automatically. The public leaderboard is described below.

`POST /api/tournaments` accepts automatic manager snapshots; authenticated `GET` and `PATCH` provide administration, and authenticated `DELETE` with `{ "confirm": "RESET SEASON" }` resets the season cutoff. A DELETE body containing the tournament `id` and `"confirm": "DELETE TOURNAMENT"` removes that individual tournament. These confirmations are distinct; deleting a tournament never resets the season. Admin mutations require the configured same-origin header. Saves use a single database transaction, unique tournament IDs and monotonic round progress to make retries safe. The device keeps a durable outbox and retries on reconnect or reopening the manager. Keep that device’s browser data until offline reports have uploaded. Results from older browser sessions without a recorded start date stay local; historical tournaments cannot be reconstructed from the old participation counts.

The `tournaments`, `tournament_results` and `tournament_season` tables are created automatically on first use using the existing database connection. The `tournaments.deleted_at` deletion-marker column is added automatically for existing databases. No new environment variables or manual migration are required. Shared profile deletion detaches its archived results; recreating the same name creates a new profile and does not inherit the deleted profile’s season points. Reading/adding player names and submitting tournament snapshots remain public. Player deletion and tournament corrections require the authenticated admin endpoints.

### Public season leaderboard and navigation

Open `/leaderboard/` from **Leaderboard** (Dutch: **Ranglijst**) in the shared navigation. The page matches the calendar’s dark surfaces, amber accents, ice-blue borders and typography. A gold season-leader card is flanked by silver and bronze challengers on larger screens; phones give the leader a full-width card above the other two. The complete standings show ranks, tournaments played and season points. Tied scores share a competition rank (1, 1, 3); names sort alphabetically within ties.

The page loads live results automatically from `/api/leaderboard`, showing real completed-tournament totals under the same year/reset rules as player administration. There are no sample players, fictional scores or preview toggles. Refresh reloads live results; loading, unavailable and empty-season states are explicit. Live standings require a connection and are not cached as an offline snapshot. The installed app shell opens offline and reports that live standings are unavailable.

The season display name is the latest released SWU game set rather than a year. `server/swu-sets.js` uses the documented public `GET https://api.swu-db.com/sets` feed ([SWU-DB API documentation](https://www.swu-db.com/api)). SWU-DB is a separate site from swudb.com, for which a documented public set API could not be verified. Selection uses release dates in Europe/Amsterdam, ignores future releases, and excludes promo, exclusive, gift-box and intro collections. Released game sets such as Icons are eligible. Set names are fetched server-side and cached for six hours per function instance; concurrent reads share the request. Failures retain the last good catalogue and retry after five minutes, with a bundled catalogue verified from [the set list](https://www.swu-db.com/sets) on 2026-12-22 as the cold-start fallback. `server/swu-sets.json` holds that fallback. No API key or new environment variables are required. The name updates independently of points: existing calendar-year totals and the admin season-reset cutoff still determine which results count.

Below 1080px the shared header uses a **Menu** button instead of page tabs. It opens a right-hand drawer containing Events, Tournament, Leaderboard, Life counter and Calculator. The panel slides as one layer and the background fades on both opening and closing. Native focus settles at the panel’s resting position before a paint-synchronized entry animation, avoiding off-screen focus scrolls on iOS; individual links do not slide separately. Pending opening/closing callbacks are invalidated when dismissed or resized; page selections finish the closing animation before navigation. Escape, the close button and tapping outside dismiss it. The native modal dialog contains keyboard focus and returns it to the menu button when closed. Resizing to desktop dismisses the drawer. Reduced-motion preferences remove the sliding animation. EN/NL remains available in the header across all pages.

The fifth app lives in `web/src/leaderboard.rs`, `web/src/bin/leaderboard.rs` and `web/leaderboard/`. The Vercel build produces `dist/leaderboard/`, including its own manifest and service worker. `/leaderboard` redirects to `/leaderboard/`; the root calendar worker leaves the leaderboard’s routes to its own worker. No extra environment variables or database changes are needed beyond tournament history.

### Page transitions and speculative loading

All five public pages include the shared `web/navigation.html` fragment through Trunk. It supplies document-based Speculation Rules with `moderate` eagerness for the brand, desktop tabs and mobile drawer links. Only the exact public app paths are eligible: `/`, `/manager/`, `/life-counter/`, `/calculator/` and `/leaderboard/`. API, admin and external destinations are outside the rules. Browsers can prefetch a destination document on navigation intent; this does not prerender or execute another app’s WebAssembly, game state, player reporting or live API reads.

`web/app-bar.css` supplies same-origin cross-document View Transitions across all five pages, including the life counter. The shared header stays in place while the page crossfades. The mobile drawer finishes closing before navigation, and reduced-motion preferences disable page animations. Speculation Rules prepare the destination; View Transitions handle the animation. Both are progressive enhancements: browsers without support keep ordinary navigation, and speculative requests are browser hints rather than a guarantee. A cold WebAssembly start can still take time because document prefetch does not execute or initialize the destination app.
