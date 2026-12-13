# Twin Suns // SWU Arnhem

Browser apps for a Star Wars: Unlimited game night: a tournament manager, a life counter and the SWU Arnhem event calendar. The manager and the life counter are Rust + Leptos apps compiled to WebAssembly; the calendar is plain HTML and JavaScript.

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

**Calendar** (`/`): the SWU Arnhem event calendar.

## Run locally

The two Rust apps are built with [Trunk](https://trunkrs.dev): install Rust with the `wasm32-unknown-unknown` target and Trunk. From `web/`:

```bash
trunk serve --open                      # the life counter
trunk serve manager/index.html --open   # the tournament manager
cargo test                              # the tests of both apps
```

Offline support is only switched on in release builds. `trunk serve` has no player database (`/api/players` is a Vercel function), so adding a typed name fails there; use **Load 12 demo players** in the manager's menu instead.

For the calendar, start any static web server from the project directory, for example `python3 -m http.server 8000`, and open [http://localhost:8000](http://localhost:8000).

`bash scripts/vercel-build.sh` builds the whole site into `dist/`, as Vercel does.

## Use on a phone

Deploy the site over HTTPS, open an app on the phone, and choose **Add to Home Screen** or **Install app** in the browser menu. The manager and the life counter each have their own service worker: after the first visit with a connection they open without one. The calendar's files are cached by the root service worker. Tournaments are kept in the browser's storage. The shared player database needs a connection; names added offline are kept on that device.

## Deploy on Vercel

1. Import this repository into Vercel.
2. In Vercel, open **Marketplace / Storage**, select the Neon database `neon-charcoal-castle`, and connect it to this project. If it is not connected yet, install Neon and select that existing database.
3. In **Settings → Environment Variables**, confirm that the connection string is available as `DATABASE_URL` for **Production**, **Preview**, and **Development**. `POSTGRES_URL`, `POSTGRES_DATABASE_URL`, and `POSTGRESS_DATABASE_URL` are also supported.
4. Push to Git. Vercel installs `@neondatabase/serverless`, deploys `api/players.js` as a serverless function, and runs `scripts/vercel-build.sh` (set in `vercel.json`). That script installs Rust and Trunk, builds the life counter into `dist/life-counter/` and the manager into `dist/manager/`, and copies the calendar into `dist/`. `vercel.json` redirects the old `/life-counter.html` and `/manager.html` to the new apps.
5. Open the manager and add a player. The function creates its `players` table automatically on first use.

Do not commit the real connection string. For local development, copy `.env.example` to `.env.local` and fill in the pooled Neon connection string. Vercel environment-variable changes apply to new deployments, so redeploy after changing them.

The player database is intentionally public: anyone who can open the app can add or delete names.

## Project structure

| File | Purpose |
| --- | --- |
| `web/` | The Rust crate with both apps: `src/life_counter/`, `src/manager/`, and their entry points in `src/bin/`. |
| `web/index.html`, `web/style.css` | Page and styles of the life counter. |
| `web/manager/` | Page, styles and app manifest of the tournament manager. |
| `web/sw.js` | Service worker template of both apps, filled in by `scripts/write-service-worker.mjs`. |
| `index.html`, `calendar-page.js`, `styles.css` | The calendar. |
| `manifest.webmanifest`, `sw.js`, `pwa.js` | Install metadata, offline cache and service-worker registration of the calendar. |
| `api/players.js` | The shared player database (Vercel function on Neon Postgres). |
| `scripts/vercel-build.sh` | Vercel build of the whole site into `dist/`. |
| `vercel.json` | Build settings, redirects from the old pages and service-worker headers. |
| `manager.html`, `app.js`, `database-ui.js`, `life-counter.html` | The old JavaScript manager and life counter, kept for reference; they are not deployed. |

## Technical notes

- The tournament is stored under `twin_suns.manager.tournament.v1` in `localStorage`; the old manager's `holotable-session-v1` is read once and left in place.
- Open tabs follow each other's changes, so two tabs don't overwrite each other.
- There is no authentication; database add/delete access is intentionally open as requested.

## Keeping this document current

`README.md` is part of the application documentation. Update it whenever a feature, workflow, scoring rule, file structure, or setup requirement changes.
