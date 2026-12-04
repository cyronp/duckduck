# Development notes

How Duck Duck is built, the decisions behind it, and what has been checked so far. For what the app does and how to run it, see the [README](../README.md).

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
  stats.rs        compute_stats, next_task, reminders_due, display_order (pure, take `now`)
  mood.rs         Mood, compute_mood, MoodTracker (hysteresis)
  speech.rs       SpeechGenerator trait + TemplateSpeech (English and Brazilian Portuguese lines)
  lang.rs         Lang (en, pt-BR) and its codes
src-tauri/
  main.rs         builder, plugins, setup, keep-alive on last window close
  tray.rs         tray icon, Show/Sync/Quit menu (re-worded on a language change), click → toggle widget, tooltip
  window.rs       the duck widget (stands on the work area's bottom, walks, naps) and the task panel window above it
  state.rs        AppState (Mutex<TaskRepo>, MoodTracker, speech, the announced reminder) + refresh()
  commands.rs     task commands (add/update/toggle/delete, edit_notion_task, notion_options), get_mascot_state,
                  open_panel, close_panel, close_widget, go_away, see_reminder, get_stage, move_widget, drag_widget
  background.rs   60 s loop: reminders (duck or toast), tooltip, tasks-changed, re-anchor widget
  busy.rs         whether Windows says not to interrupt (fullscreen app, presentation, locked screen)
  notion.rs       Notion sync of any number of databases: a token each in the keychain, 5 min loop, connect/remove, notion-changed
  settings.rs     language, task view, nap delay, reminder offsets (settings table) and autostart (plugin), settings-changed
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
  widget stays small (220×232 compact) and *it* walks. `wander.ts` picks the
  actions and calls `move_widget(x)` once per step (3 px, one sprite pixel at 3×,
  every 100 ms, or 50 ms when the duck is panicking). Rust clamps `x` to the
  work area and keeps the window on the taskbar. That costs a few IPC calls a
  second. Steps and drags reuse the work area read in the last 2 s instead of
  asking Windows for the monitor (and the window's size) every time; opening a
  window and the 60 s tick always read it fresh. Hovering the duck or the chatbox (not the transparent gaps) sits it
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
  hidden on the first click on **Tasks**, shows itself once its page has
  loaded (about 0.5 s), and is only shown and hidden after that, so later
  clicks open it at once (about 0.1 s). Until that first click it costs no
  WebView2 renderer (about 20 MB); closing the duck destroys it again.
  `open_panel` is an async command because creating a window from a sync
  command deadlocks on Windows. Rust emits `panel-changed` so the duck page knows to sit still and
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
- **The duck naps when left alone.** After the nap delay in the settings (5
  min by default; 5/10/15/30 or never) without being pointed at, clicked,
  dragged or used through the task panel, the page sinks the duck below the
  window's bottom edge (the top of the taskbar, so it ducks under it) and
  calls `go_away`, which hides the window. Hidden, not transparent: a
  transparent window would still take clicks. The page stays loaded, so it
  comes back at once and costs no rebuild; the walk is paused meanwhile. The
  first nap, the duck first says that the tray icon calls it back. The tray
  click and **Show duck** wake it; a second tray click closes it as before.
  `come_back` shows the window with `SW_SHOWNOACTIVATE`, so a duck popping
  up never takes the keyboard from what you're typing in.
- **Reminders at several offsets, without a migration.** Reminders go off at
  the offsets picked in the settings (1 day, 2 h, 1 h, 30 min, 15 min; 2 h
  and 15 min by default). `notified_at` now means "the last reminder went out
  then": a task is reminded for the smallest offset it's within unless
  `notified_at` is already inside that offset. So each offset fires once,
  offsets missed while the PC slept collapse into the nearest one, and a new
  due date (which clears `notified_at`) starts over. At night (23–7) only the
  offsets of 2 h or less go off; the others wait for the morning.
- **One channel per reminder.** The nearest due reminder is said by the duck,
  which comes back from a nap for it, hops, and keeps it in the chatbox
  (counting down) until it's pointed at, then for one more minute. It doesn't
  nap while a reminder is unseen. Other reminders of the same tick, and any
  while the duck is closed, become Windows notifications. While Windows says
  not to interrupt (`SHQueryUserNotificationState`: fullscreen app or game,
  presentation mode, locked screen) a napping duck stays away and a
  notification goes out instead, which Do not disturb can hold back.
- **`DUCKDUCK_DATA_DIR`** points a debug build at another folder for
  `tasks.db`, so trying things out doesn't touch the installed app's tasks.
  Release builds ignore it.
- Tauri **3.0 alphas** are on crates.io. The app stays on Tauri 2 (2.13) as the
  handoff specifies.

## Baseline

Release build (`tauri build --no-bundle`) on Windows 11 (Ryzen 5 3600, 12
threads, WebView2 158), with 13 tasks, measured on 2026-12-02 with
`Get-Process` and the WMI process counters over 5 minutes, starting 15 s after
launch. The duck columns add up the app and all of its WebView2 child
processes.

| Metric | Duck wandering, panel never opened | Panel open (duck sits) | Duck closed (tray only) |
|---|---|---|---|
| Processes | 1 + 6 WebView2 | 1 + 7 WebView2 | 1 |
| Memory (Task Manager) | ~80–95 MB | ~115 MB | 6 MB |
| Private bytes | ~170 MB | ~205 MB | 7 MB |
| CPU, % of one core | ~1.5–4% (0.1–0.3% of the CPU), peaks ~9% in a busy minute | ~0.5% | ~0% |
| Executable size | 8.1 MB | | |

- **Walking is nearly all of the CPU.** Each step is an IPC call, a window
  move, a re-render and a composite, split between the duck's renderer, the
  GPU process, the WebView2 browser process and the app. The duck sitting
  (panel open) costs ~0.5%. The looping CSS animations (blink, talk, z's) are
  negligible. Since the duck's actions are random, a 60 s sample swings a lot;
  compare 5-minute runs.
- **No leaks seen:** memory and handle counts stayed flat over 5 minutes.
- **Startup:** about 0.7 s from launch until the duck shows its task count
  (1.2 s on the very first launch).
- Building the panel on first use took ~20 MB (Task Manager) off the default
  footprint. Caching the work area cut the app process's CPU per unit of
  walking from 0.28 to 0.12 of the renderer's, and the browser process's from
  0.35 to 0.18 (two 5-minute runs).
- The executable grew from 4.6 MB to 8.1 MB with the Notion client
  (`reqwest` and its TLS stack).

Task Manager groups the WebView2 processes under the app. Its "Memory" column
(private working set) is the number to compare. Update this table with it.

## Verified so far

- `cargo test -p core`: 47 tests pass (stats boundaries at now, 15 min, 2 h
  and local midnight, reminder offsets firing once and collapsing, every mood and the priority order, hysteresis, speech, and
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
  `open_panel`, and `Esc` calls `close_panel`. In the release build (through
  UI Automation) **Tasks** shows the panel centred above the duck, the first
  time once its page has loaded and instantly after that, and closing it
  hides it and brings the chatbox back. Its memory is in the Baseline.
- Every mood and pose of the sprite was rendered and checked side by side.
- The transparent window renders over the desktop as intended.
- A task inserted with a due time 10 min ahead was notified on the next tick:
  `show()` returned OK and `notified_at` was set, so it can't fire twice.
- All six duck moods render (checked in a browser with a mocked Tauri bridge).
- Naps and reminders, in a debug build on a throwaway database
  (`DUCKDUCK_DATA_DIR`): left alone, the duck showed the first-nap notice and
  hid its window 5 min after launch (and `duck.nap_explained` was saved); at
  the first tick after a task came within 2 h it came back saying the
  reminder, `notified_at` was set, and the foreground window stayed the
  browser in use. With a mocked bridge and a fake clock: an unseen reminder
  kept it out for 10 more minutes, pointing at it called `see_reminder`, and
  the next nap came 5 min later without the notice.

## Still to verify by hand

- [ ] Pointing at the duck or the chatbox sits it down. Clicking the duck makes it quack and hop.
- [ ] After **x**, a tray left-click (or **Show duck**) brings the duck back where it was. Another tray click closes it.
- [ ] Typing in the new-task form works. The widget takes focus when you click into it.
- [ ] A task due in 10 min turns the duck **Alert**, and the duck says the reminder within 60 s (a toast instead if the duck is closed).
- [ ] In a fullscreen game or presentation, a reminder for a napping duck arrives as a toast and the duck stays away.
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
