# Task Mascot

A Windows desktop widget: a little yellow pixel-art duck that wanders along
the top of your taskbar and keeps an eye on your tasks. A chatbox follows it
around with what it has to say about what's coming up or overdue, and its mood
follows the state of your list. Press **Tasks** and your list opens on a card above
it, with an **+ Add task** button that switches the card to a new-task form.

This is the **MVP**: local tasks plus a Notion sync (check tasks off from the app), template speech, a pixel duck drawn from a PNG sprite sheet.

## Run it

Prerequisites (Windows 10/11):

- Rust stable with the MSVC toolchain (`rustup`)
- Visual Studio Build Tools with the "Desktop development with C++" workload
- Node 20+
- WebView2 (ships with Windows 10/11)

```sh
npm install          # installs the Tauri CLI and the ui/ workspace
npm run dev          # = tauri dev: starts Vite on :1420 and the app
cargo test -p core   # domain logic tests
npm run build        # release build + installers (tauri build)
```

`cargo tauri dev` also works if you install the CLI with `cargo install tauri-cli --version "^2"`.
The npm script uses the same CLI from `node_modules`, which skips that compile step.

The first launch opens a short onboarding in a window in the middle of the
screen: the duck and what **Duck Duck** does, then a pick of how the task list
looks (the same cards as in the settings), then connecting Notion or **Skip for
now**. **Let's go** closes it and brings the duck out. It shows once: finishing
it, or closing the window, saves `app.onboarded` in the settings table (delete
that row to see it again).

On launch the duck drops in at the bottom-right corner, standing on the
taskbar, and stays on top of other windows. It wanders around on its own:
pottering back and forth in the bottom-right corner (a 240 px strip, so it
never strays toward the middle of the screen), sitting, plopping down for a rest, quacking and
hopping, flapping its wings, looking around. The chatbox above it follows
wherever it goes.

- **Point at the duck or its chatbox** and it sits down to listen. **Click the
  duck** and it quacks.
- **Drag the duck** anywhere on the screen. While it's held it panics: legs
  kicking, wings flapping, trembling. Let go and it flutters slowly back down
  to the taskbar, lands with a plop, and from then on wanders around the spot
  it landed on. Picking it up closes the task card.

- **Tasks** (in the chatbox) swaps the chatbox for your list, on a card just
  above the duck. **+ Add task** swaps it for a form (title, and optionally a
  description, start and due date); adding or **Cancel** brings the list back.
  The duck stays put while it's open. **_** (minimize) or `Esc` on the list
  tucks the card away and brings the chatbox back.
- **›** at the end of a row opens the task's full view: a status badge, the
  title, dates, description and, for a Notion task, all of its page's
  properties. **Edit** opens a form for everything; **Delete** (asks once)
  removes a local task. `Esc` steps back: from the form to the task, from the
  task to the list.
- **x** (top-right of the bubble) closes the widget. The app keeps running in
  the tray.
- **Tray icon:** left-click toggles the widget. Right-click opens a menu with
  **Show duck**, **Sync Notion** and **Quit**.

Tasks are stored in `%APPDATA%\com.taskmascot.desktop\tasks.db`.

### Settings

The **•••** button in the task card's header opens the settings page:

- **Open on startup:** starts the app when you sign in (a `Run` registry
  entry, through `tauri-plugin-autostart`). Under `tauri dev` this registers
  the dev build's executable.
- **Language:** English or Brazilian Portuguese, for the panel, the duck's
  lines, notifications and the tray. Until one is picked it follows the OS
  locale. Errors from the backend (e.g. Notion's) stay in English.
- **Task list:** how the card lays out your tasks, each choice shown with a
  little drawing of it:
  - **Grouped** (the default): tight rows under headers you can fold:
    Overdue, Today, Next 7 days, Later, No date and Done (folded to start with).
  - **Search & filters:** a search box in place of the title, tabs with counts
    (Open, Late, Today, Notion, Done), and when each task is due under it.
    `Esc` clears the search.
  - **Agenda:** a timeline by day with a red line at the current time. It
    opens scrolled to today; **↑ n late** goes back up to overdue days.
- **Notion sync:** see below.

### Notion

The settings page's Notion section (and the onboarding) connects Notion
databases, as many as you like:

1. Create an internal integration at notion.so/profile/integrations and copy its secret.
2. In the database, **•••** → **Connections** → add the integration.
3. Paste the secret and the database's link, then **Connect**. For another
   database the secret can be **Same secret as “…”** a database already
   connected: one integration usually covers a whole workspace.

Each connected database gets a card: its Notion icon and title (click to open
it in Notion), how many of its tasks are open, overdue and done, which
properties give the due date and "done", when it last synced, and its error if
the last sync failed. **Remove** (asks once) forgets it and its tasks here,
leaving the others alone.

Their pages show up as tasks with the Notion icon; click the icon to open the
page in Notion. All databases are pulled at startup, every 5 minutes, and on
**Sync now** or the tray's **Sync Notion**. Each keeps its secret in the OS
keychain (`notion-token:<database id>`) and its tasks under the source
`notion:<database id>`. A single database connected by an older version moves
over on the next start.

Changes made in the app go to Notion: checking a task off (or back on), and
anything saved from its **Edit** form (title, text, numbers, selects, tags,
status, dates, checkboxes, links, emails, phones). Only the fields you changed
are sent, in one update, and the app shows the page as Notion sends it back.
Text is edited as plain text, so saving a changed text field drops its
formatting (bold, links, mentions). What Notion computes (formulas, rollups,
created/edited times) and people, relations and files are shown but can't be
edited here. Pages can't be deleted from the app.

The properties the app uses for its own views are picked automatically:

- **Title:** the database's title property.
- **Description:** a text property named *Description*, *Notes*, *Summary* or
  *Details*, else the first text property.
- **Start:** a date property named *Start*, *Start date* or *Begin*.
- **Due date:** another date property named *Due*, *Due date*, *Deadline* or
  *Date*, else the first other date property. A date without a time is due at
  23:59 that day. If it's a range, the task is due at its end and starts at its
  start (unless there's a start property).
- **Done:** a checkbox named *Done* or *Completed*, else a status property
  (done = an option in its *Complete* group), else any checkbox. Checking a
  status task off sets the first *Complete* option (usually *Done*);
  unchecking it sets the first *To-do* option (usually *Not started*).

Writing back needs the integration's **Update content** capability (on by
default for new integrations). The database's schema (which properties hold
what, and the options of selects and statuses) is saved with each sync, so the
edit form works right after the app starts.

Pending pages are synced, plus pages edited in the last week, so recently
finished tasks still count for the duck. The secret is kept in Windows
Credential Manager. **Disconnect** deletes it and removes the synced tasks
from the app (the pages in Notion stay).

## Layout

```
crates/core/      domain logic, no Tauri dependency (package `core`, lib `mascot_core`)
  model.rs        Task, NewTask, RemoteTask, Stats
  db.rs           TaskRepo (rusqlite, bundled SQLite) + PRAGMA user_version migrations,
                  update (local edits), sync_source (upsert + prune synced tasks),
                  upsert_synced (one task after a write-back), settings table
crates/notion/    Notion API client: reads tasks, writes edits back (package `notion`, lib `mascot_notion`)
  lib.rs          Client: database lookup, schema, paginated data source query, page update; parse_database_id
  mapping.rs      Schema + Mapping: picks title/description/start/due/done properties, builds the
                  query filter, page → RemoteTask, done → page update
  fields.rs       every page property as a Field (stored as the task's `properties` JSON), edits → page update
  stats.rs        compute_stats, next_task, tasks_to_notify, display_order (pure, take `now`)
  mood.rs         Mood, compute_mood, MoodTracker (hysteresis)
  speech.rs       SpeechGenerator trait + TemplateSpeech (English and Brazilian Portuguese lines)
  lang.rs         Lang (en, pt-BR) and its codes
src-tauri/
  main.rs         builder, plugins, setup, keep-alive on last window close
  tray.rs         tray icon, Show/Sync/Quit menu (re-worded on a language change), click → toggle widget, tooltip
  window.rs       the duck widget (stands on the work area's bottom, walks) and the task panel window above it
  state.rs        AppState (Mutex<TaskRepo>, MoodTracker, speech) + refresh()
  commands.rs     task commands (add/update/toggle/delete, edit_notion_task, notion_options), get_mascot_state,
                  open_panel, close_panel, close_widget, get_stage, move_widget, drag_widget
  background.rs   60 s loop: toasts, tooltip, tasks-changed, re-anchor widget
  notion.rs       Notion sync of any number of databases: a token each in the keychain, 5 min loop, connect/remove, notion-changed
  settings.rs     language (settings table) and autostart (plugin), settings-changed
  onboarding.rs   the first-run window, in place of the duck until it's finished
ui/               Svelte 5 + TypeScript + Vite
  src/lib/api.ts  typed invoke() wrappers
  src/lib/i18n.svelte.ts the page's words in each language, t() and the reactive current language
  src/lib/fields.ts status badge, Notion colors, field order, edit-form drafts; src/lib/time.ts date formats
  src/assets/sprites/ duck.png + duck.json: the duck's sprite sheet (Aseprite "Hash" JSON)
  src/lib/sprite.ts sprite sheet types + loader; src/lib/duck.ts loads the duck's sheet
  src/lib/wander.ts the duck's behaviour: random mood-weighted actions + walking, panic when held, falling back down
  src/lib/drag.ts  picking the duck up: click vs drag, latest-position-only window moves
  src/App.svelte  the duck window: duck + chatbox; TaskPanel.svelte is the panel window and Onboarding.svelte the
                  first-run window (main.ts picks by window label); BigDuck draws the duck large for it
  src/components/ Mascot (stacks the duck's layers), Sprite (draws one sheet frame), SpeechBubble (the following chatbox),
                  GroupedTaskList / FilteredTaskList / AgendaTaskList (the list's views, built from TaskCheck, DueChip
                  and RowButtons), TaskDetail (full view), TaskForm (add/edit a local task), NotionTaskForm + FieldInput
                  (edit a Notion task), FieldView (one property, read-only), Settings (the settings page), ViewPicker
                  (its view cards), NotionSettings (its Notion section: a NotionDatabaseCard per database, NotionConnectForm to add one), NotionIcon, DotsIcon
  src/lib/views.ts  what the views share: buckets, sorting by due date, agenda days, search
```

Data flow: every mutation and every background tick calls `state::refresh`,
which recomputes the mood, updates the tray tooltip and emits `tasks-changed`.
The UI listens for that event and re-fetches `list_tasks` + `get_mascot_state`.

## Decisions and deviations from the handoff

- **An always-on widget instead of a popup (changes §5.6).** The handoff had
  the window open on a tray click and close when it lost focus. Now it opens at
  startup without taking focus and stays open. It's always on top and stands
  on the bottom of the primary monitor's **work area** (`Monitor::work_area`),
  i.e. directly on a bottom taskbar. The 60 s tick re-applies the position, so
  the widget follows taskbar and resolution changes. The close button destroys
  the window and the tray brings it back where the duck last was. The
  positioner plugin and the blur/reopen-guard logic were removed because nothing
  needs them now.
- **The duck walks by moving the whole window.** A full-width transparent strip
  above the taskbar would block clicks along the bottom of every app. So the
  widget stays small (220×200 compact) and *it* walks. `wander.ts` picks the
  actions and calls `move_widget(x)` once per step (3 px, one sprite pixel at 3×,
  every 100 ms, or 50 ms when the duck is panicking). Rust clamps `x` to the
  work area and keeps the window on the taskbar. That costs a few IPC calls a
  second. Hovering the duck or the chatbox (not the transparent gaps) sits it
  down, so the buttons stay put under the cursor. It also sits while the task
  panel is open. Leaving waits 300 ms, so moving between the chatbox and the
  duck doesn't make it stand up for a step. While another always-on-top window
  (e.g. a fullscreen game) covers it, WebView2 pauses its timers and the duck
  stops walking until it's visible again.
- **Dragging lifts the window off the taskbar.** Pointer events on the duck
  (`drag.ts`) call `drag_widget(x, lift)`, where `lift` is how far above the
  taskbar the window hangs; Rust clamps both to the primary monitor's work area
  and every re-anchor keeps the lift. A press becomes a drag after 4 px, and the
  pointer is captured only then, so a plain click still reaches the duck and
  quacks. Only the latest position is sent, one call at a time. On release,
  `wander.ts` flutters it down (speeding up to 220 px/s, in whole sprite
  pixels) and re-centres its walking range on where it landed. Reopening the
  widget always puts it back on the taskbar.
- **The task panel is its own window.** It used to be the duck window growing
  to 360×580, but a WebView2 window that grows upward shows its old frame at
  the new top for a moment, so the duck and chatbox blinked. Now **Tasks**
  calls `open_panel` with the duck's top edge, and Rust shows a 360×420
  `tasks` window whose bottom sits just above the duck, centred on it and kept
  on screen. The duck page hides the chatbox while the panel is open. The duck window never resizes. The panel window is built
  hidden together with the duck and only shown and hidden after that: building
  it on demand meant waiting for a new webview to load on every click. That
  costs one more WebView2 renderer while the duck is open. `open_panel` is an
  async command because creating a window from a sync command deadlocks on
  Windows. Rust emits `panel-changed` so the duck page knows to sit still and
  hide the chatbox, and the panel goes back to the list each time it's hidden.
- **Behaviour is random but weighted by mood.** Happy and proud ducks idle,
  sit, plop down and flap more. Alert and worried ducks pace and look around.
  Desperate ducks run and hop. Sleeping ducks doze with Z's. Movement uses
  whole-pixel steps (`steps()` animations, 3 px window steps) to stay in the
  pixel-art style.
- **Cost of always-on:** WebView2 now runs whenever the duck is visible (see
  Baseline). Closing the widget with **x** drops back to the tray-only
  footprint.
- **The `core` package's library is named `mascot_core`.** A library named
  `core` would shadow Rust's built-in `core` crate. The package is still `core`,
  so `cargo test -p core` works.
- **`SpeechGenerator::speak` also takes `now`.** The trait needs the time to say
  "40 min left", and taking it as a parameter keeps generators deterministic and
  testable. `TemplateSpeech` rotates its 2–3 lines every 30 s based on `now`, not
  randomly, so the line doesn't change on every refresh.
- **`compute_stats` is generic over the time zone** (`DateTime<Tz>`). The app
  passes `Local::now()`. Tests pass a fixed UTC−3 offset, so they don't depend on
  the machine's time zone.
- **State holds `Mutex<TaskRepo>`**, which owns the `rusqlite::Connection`,
  instead of a bare `Mutex<Connection>`.
- **Command arguments are snake_case** (`due_at`), via
  `#[tauri::command(rename_all = "snake_case")]`, to match the documented
  contract. Tauri's default would be `dueAt`.
- **`list_tasks` hides tasks completed before today.** It returns pending tasks
  (by due date, undated last) followed by the ones completed today. Older
  completed tasks stay in the database.
- **Mood hysteresis is implemented as specified.** A worse mood shows at once,
  and any other change waits 30 s. So when you complete overdue tasks, the
  mascot stays *Desperate* for 30 s before it calms down. To avoid waiting for
  the next 60 s tick, `refresh` schedules a one-shot refresh for the moment the
  calmer mood may show.
- **Transparent, floating window.** The window is undecorated, `transparent`,
  has `shadow(false)` (otherwise Windows adds a 1px border and rounded corners)
  and an alpha-0 background, which is what makes the WebView2 layer transparent.
  `no_redirection_bitmap` avoids a white flash. Only the duck and the pixel cards
  are drawn. The window is still a rectangle for input, so clicks on the
  see-through gaps go to the widget, not to what's behind it. When the panel is
  open, the task card sits just above the duck, so a short list leaves the
  empty space at the top.
- **Pixel style.** The duck is an original 24×21 side-view sprite in the
  chunky-outline style of classic pixel ducks, kept in the sprite sheet
  `ui/src/assets/sprites/duck.png`. It has two walking leg frames, a raised-wing frame, an
  open beak (quack/talk), a closed eye (blink, plop, sleep) and per-mood
  overlays: blush, happy ^ eye, wide eyes, brows, sweat, tears, sparkle, Z's. It
  faces right by mirroring. `Mascot.svelte` stacks these layers with the
  `Sprite` component, scaled 3x with `image-rendering: pixelated`.
- **Editing the duck.** Each frame of `duck.png` is a full 24×21 layer of the
  same canvas, laid out in a 4-column grid, so any pixel editor works. In
  Aseprite, *File → Import Sprite Sheet* with 24×21 cells. `duck.json` maps
  frame names to their cells, in Aseprite's "Hash" export format; trimmed or
  packed sheets work too, since `Sprite` honours `spriteSourceSize`. To export
  from an `.aseprite` file with one layer per frame name:
  `aseprite -b duck.aseprite --split-layers --ignore-empty --filename-format "{layer}" --sheet duck.png --data duck.json --format json-hash`.
  Frame names are type-checked: a missing frame (say `face-<mood>` for a new
  mood) fails `npm run check`. The cards use notched box-shadow outlines with
  hard drop shadows. The font is Pixelify Sans (OFL), bundled through
  `@fontsource`, so nothing is fetched at runtime.
- **`Mascot` interface grew.** Besides `mood` and `speaking` it now takes
  `action`, `facing` and `frame` from the wanderer. A future Rive version should
  accept the same inputs.
- **Reopening after close recreates the window** instead of hiding and
  showing it, so a closed widget costs no WebView2 memory. Debug builds log
  `duck widget ready in N ms`. It was 439 ms at startup under `tauri dev`. A
  release build should be faster; measure it there if reopening feels slow.
- **Notifications in dev** show "Windows PowerShell" as the sender. Per the
  Tauri docs, the app name and icon only appear for an installed app.
- **CSP is `null`.** The app loads only bundled local content, and a strict CSP
  that also works with Vite's dev server needs testing. Listed under next steps.
- Tauri **3.0 alphas** are on crates.io. The app stays on Tauri 2 (2.13) as the
  handoff specifies.

## Baseline

Release build (`tauri build --no-bundle`) on Windows 11, measured with
`Get-Process` 20 s after start. The "widget open" column adds up the app and
all of its WebView2 child processes.

| Metric | Widget open (default, duck wandering) | Widget closed (tray only) |
|---|---|---|
| Processes | 1 + 6 WebView2 | 1 |
| Private bytes | ~164 MB total | 5.3 MB |
| CPU | ~7% of one core (0.6% of 12 cores), 20 s average | idle |
| Executable size | 4.6 MB | |

Task Manager groups the WebView2 processes under the app. Its "Memory" column
(private working set) is the number to compare. Update this table with it.

## Verified so far

- `cargo test -p core`: 32 tests pass (stats boundaries at now, 15 min, 2 h
  and local midnight, every mood and the priority order, hysteresis, speech, and
  the repo including persistence across reopen).
- `crates/core` has no `tauri` dependency.
- On start-up the widget appears without taking focus at the bottom-right of
  the work area (window bottom at y = 1032 = top of the taskbar), and the app
  creates `tasks.db`.
- The duck walks: sampling the window every 0.5 s showed it moving one sprite
  pixel at a time (measured at the earlier 5× scale, ~38 px/s) along the taskbar with its bottom fixed at y = 1032, idling in
  between walks.
- **x** destroys the window and the process keeps running. This was pressed
  through UI Automation, without mouse clicks.
- The separate task panel window was checked in a browser with stubbed Tauri
  calls: the panel page renders, **Tasks** sends the duck's top to
  `open_panel`, and `Esc` calls `close_panel`. Showing it in the real app, and
  the Baseline memory with the extra webview, haven't been measured yet.
- Every mood and pose of the sprite was rendered and checked side by side.
- The transparent window renders over the desktop as intended.
- A task inserted with a due time 10 min ahead was notified on the next tick:
  `show()` returned OK and `notified_at` was set, so it can't fire twice.
- All six duck moods render (checked in a browser with a mocked Tauri bridge).

## Still to verify by hand

- [ ] Pointing at the duck or the chatbox sits it down. Clicking the duck makes it quack and hop.
- [ ] After **x**, a tray left-click (or **Show duck**) brings the duck back where it was. Another tray click closes it.
- [ ] Typing in the new-task form works. The widget takes focus when you click into it.
- [ ] A task due in 10 min turns the duck **Alert**, and one toast arrives within 60 s.
- [ ] 3 past-due tasks turn it **Desperate**. Completing 2 → **Worried** (after the 30 s hold). Completing the last → **Happy**/**Proud**.
- [ ] **Quit** exits the app.
- [ ] On a fresh install the onboarding opens centered, drags by its top strip, saves the picked view, connects or skips Notion, and **Let's go** brings the duck out. It doesn't open on the next launch.
- [ ] With the taskbar on another edge, or a second monitor, the widget still lands somewhere sensible. It always uses the primary monitor's bottom-right.

## Next steps (not in the MVP)

- **Providers:** `trait Provider { async fn pull(cursor); async fn push(change) }`
  for Google Calendar (OAuth PKCE + `syncToken`), Microsoft Graph (delta
  queries), Notion and ICS/CalDAV. Tokens go in Windows Credential Manager via
  `keyring`. `source` and `external_id` are already in the schema.
- **Rive:** replace `Mascot.svelte` with a `.riv` state machine driven by the
  same `mood` and `speaking` inputs.
- **AI speech:** `LlmSpeech: SpeechGenerator`. The mood stays deterministic and
  the LLM only writes the line.
- Click-through on the transparent gaps (toggle `set_ignore_cursor_events` from
  hit-testing in the page), picking the duck up and dropping it somewhere else,
  walking across monitors, more animations (pecking, preening, swimming in a
  puddle when it rains...).
- Strict CSP, single-instance guard, updater (Tauri updater or
  Velopack), signed installer.
- Editing tasks (title and due date), notes in the UI, recurring tasks.
