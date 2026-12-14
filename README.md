<h1 align="center">
  <img src="src-tauri/icons/128x128.png" alt="" width="56" valign="middle" style="image-rendering: pixelated" /> Duck Duck
</h1>

<p align="center">
  <img src="docs/assets/badge-platform.svg" alt="Platform: Windows" />
</p>

<h3 align="center">A little pixel duck that lives on your taskbar and keeps an eye on your tasks.</h3>

<p align="center">
  It wanders along the top of the taskbar, tells you what's coming up or overdue, and its mood follows your list:
  happy when you're on top of things, worried when something slips. Your tasks are one click away, local or synced with Notion.
</p>

<p align="center">
  <img src="docs/assets/readme-hero.png" alt="Duck Duck on the Windows taskbar with its task card open: an overdue task, two for today, three for the next 7 days, and Notion tasks marked with the Notion icon" width="960" />
</p>

## Features

- **A duck with a life of its own.** It potters around the bottom-right corner of the screen, sits, plops down for a rest, quacks, hops, flaps its wings and looks around. Point at it and it sits down to listen; click it and it quacks.
- **It says what's next.** A chatbox follows it around with a line about your list: the task that's due next, how long ago something was due, or a well done after a productive day.
- **Its mood is your list's mood.** Six moods, each with its own face and way of moving.
- **Pick it up.** Drag the duck anywhere on the screen. It panics while it's held, then flutters back down to the taskbar and makes wherever it landed its new spot.
- **Your tasks, one click away.** **Tasks** opens your list on a card right above the duck: add, check off, edit and delete tasks without leaving what you're doing.
- **Three ways to see the list.** Grouped by when things are due, searchable with filter tabs, or as an agenda by day.
- **Notion sync.** Connect as many Notion databases as you like. Their pages show up as tasks, and checking one off or editing it writes the change back to Notion.
- **Reminders.** 2 hours and 15 minutes before a task is due (or 1 day, 1 hour, 30 minutes: pick in the settings), the duck pops up to tell you. A Windows notification when it's closed or you're in a fullscreen app.
- **Naps.** Left alone for 5 minutes, the duck ducks under the taskbar. A reminder or the tray icon brings it back.
- **English and Brazilian Portuguese.** The duck, the panel, notifications and the tray.
- **Out of the way.** Close the duck with **x** and the app stays in the tray, using a few MB of memory, until you bring it back.

## The duck

<p align="center">
  <img src="docs/assets/readme-chatbox.png" alt="The duck on the taskbar, worried, with its chatbox saying a task was due 2 hours ago and a Tasks button showing 8 tasks, 1 of them late" width="480" />
</p>

The duck starts out in the bottom-right corner, standing on the taskbar, on top of other windows. Its mood is picked from your list, and how it behaves follows the mood:

| Mood          | When                                       | What the duck does                      |
| ------------- | ------------------------------------------ | --------------------------------------- |
| **Desperate** | 3 or more tasks are overdue                | Runs back and forth, hops and flaps     |
| **Worried**   | A task is overdue                          | Paces and keeps looking around          |
| **Alert**     | A task is due within 2 hours               | Paces, with the odd look around         |
| **Sleeping**  | It's night (23:00 to 7:00) and all is calm | Dozes with Z's                          |
| **Proud**     | You finished 3 or more tasks today         | Flaps its wings and hops about          |
| **Happy**     | Everything else                            | Idles, sits, plops down, walks around   |

A worse mood shows right away. A better one waits 30 seconds, so the duck takes a moment to calm down after you clear your overdue tasks.

- **Tasks** in the chatbox opens your list. The count next to it is how many are open, and a red **n!** how many are late.
- **x** closes the duck. The app keeps running in the tray: left-click the tray icon to bring the duck back, or right-click it for **Show duck**, **Sync Notion** and **Quit**.

## Your tasks

<p align="center">
  <img src="docs/assets/readme-views.png" alt="The three task list views side by side: grouped by due date, search with filter tabs, and an agenda by day with a line at the current time" width="960" />
</p>

The task card opens right above the duck, and the duck stays put while it's open. Pick how it lays out your list in the settings (**•••**):

- **Grouped** (the default): tight rows under headers you can fold: Overdue, Today, Next 7 days, Later, No date and Done.
- **Search & filters:** a search box, tabs with counts (Open, Late, Today, Notion, Done), and when each task is due.
- **Agenda:** a timeline by day with a red line at the current time. **↑ n late** scrolls up to overdue days.

**+ Add task** opens a form for a title and, optionally, a description, a start and a due date. **›** at the end of a row opens the task's full view, with **Edit** and **Delete**. `Esc` steps back, and on the list tucks the card away.

## Notion

Connect Notion databases from the settings, or during the first-run setup:

1. Create an internal integration at [notion.so/profile/integrations](https://www.notion.so/profile/integrations) and copy its secret.
2. In your database, **•••** → **Connections** → add the integration.
3. Paste the secret and the database's link, then **Connect**. Another database can reuse a secret you already entered: one integration usually covers a whole workspace.

Pages show up as tasks with the Notion icon (click it to open the page). Every database is synced at startup, every 5 minutes, and on **Sync now**. Checking a task off, or saving its **Edit** form, writes the change to the page: titles, text, numbers, selects, tags, status, dates, checkboxes, links, emails and phones. What Notion computes (formulas, rollups) and people, relations and files are shown but can't be edited.

The app finds the right properties on its own: the title, a description (*Description*, *Notes*…), a due date (*Due*, *Deadline*, *Date*…), a start date, and what marks a task done (a *Done* checkbox or a status in its *Complete* group). Each connected database gets a card in the settings with its open, overdue and done counts, when it last synced, and any error.

## Install

Download the installer from the [latest release](https://github.com/cyronp/duckduck/releases/latest): **`Duck.Duck_<version>_x64_en-US.msi`** (recommended, fewer Windows Defender false positives), or `Duck.Duck_<version>_x64-setup.exe`. It runs on Windows 10 and 11, which ship with WebView2.

The installers aren't code-signed yet, so Windows SmartScreen may warn the first time: **More info** → **Run anyway**.

### Build from source

Prerequisites (Windows 10 or 11):

- Rust stable with the MSVC toolchain (`rustup`)
- Visual Studio Build Tools with the "Desktop development with C++" workload
- Node 20+
- WebView2 (ships with Windows 10 and 11)

```sh
npm install          # installs the Tauri CLI and the ui/ workspace
npm run build        # release build + installers (tauri build)
```

The installers land in `target/release/bundle/`. The first launch opens a short setup: meet the duck, pick how your list looks, connect Notion or **Skip for now**, then **Let's go** brings the duck out.

To start the app when you sign in, turn on **Open on startup** in the settings.

## Privacy

Duck Duck has no account, no telemetry and no analytics. It runs on your machine:

- **Your tasks stay local**, in `%APPDATA%\com.taskmascot.desktop\tasks.db`.
- **Notion is the only service it talks to,** and only when you connect a database: it reads and updates that database's pages through Notion's API.
- **Your Notion secrets are kept in Windows Credential Manager,** not in the database. Removing a database deletes its secret and its tasks from the app; the pages in Notion stay.

## Run from source

```sh
npm install
npm run dev          # = tauri dev: starts Vite on :1420 and the app
cargo test -p core   # domain logic tests
npm run check --workspace ui   # Svelte and TypeScript checks
```

`cargo tauri dev` also works if you install the CLI with `cargo install tauri-cli --version "^2"`. The npm script uses the same CLI from `node_modules`, which skips that compile step.

Built with [Tauri 2](https://tauri.app) and Rust, and a Svelte 5 + TypeScript UI. The duck is an original 24×21 pixel-art sprite sheet in `ui/src/assets/sprites/`, which any pixel editor (or Aseprite) can edit.

<details>
<summary>Repository layout</summary>

| Path                  | What it is                                                                   |
| --------------------- | ---------------------------------------------------------------------------- |
| `crates/core`         | Domain logic with no Tauri dependency: tasks, SQLite, stats, moods, speech   |
| `crates/notion`       | Notion API client: reads databases, maps properties, writes edits back       |
| `src-tauri`           | The desktop app: windows, tray, commands, background loop, Notion sync       |
| `ui`                  | Svelte 5 + TypeScript + Vite: the duck, its chatbox, the task card, settings |
| `docs/development.md` | Architecture, design decisions, baseline numbers and what's been verified    |

</details>

See [docs/development.md](docs/development.md) for how it all fits together, the decisions behind it and what's next.
