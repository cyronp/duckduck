# Task Mascot

A Windows system-tray app with a pixel-art duck that keeps an eye on your
tasks. Click the tray icon and the duck pops up over your desktop with your
tasks on floating cards. It tells you what's coming up or overdue, and its mood
follows the state of your list.

This is the **MVP**: local tasks only, template speech, a pixel duck drawn in SVG.

## Run it

Prerequisites (Windows 10/11):

- Rust stable with the MSVC toolchain (`rustup`), 1.94 or newer (the positioner plugin needs it)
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

The app starts as a **tray icon only**. Left-click it to toggle the mascot
window. Right-click it for **Open** and **Quit**. Tasks are stored in
`%APPDATA%\com.taskmascot.desktop\tasks.db`.

## Layout

```
crates/core/      domain logic, no Tauri dependency (package `core`, lib `mascot_core`)
  model.rs        Task, NewTask, Stats
  db.rs           TaskRepo (rusqlite, bundled SQLite) + PRAGMA user_version migrations
  stats.rs        compute_stats, next_task, tasks_to_notify, display_order (pure, take `now`)
  mood.rs         Mood, compute_mood, MoodTracker (hysteresis)
  speech.rs       SpeechGenerator trait + TemplateSpeech
src-tauri/
  main.rs         builder, plugins, setup, keep-alive on last window close
  tray.rs         tray icon, Open/Quit menu, click → toggle window, tooltip
  window.rs       mascot window built on demand, destroyed on blur
  state.rs        AppState (Mutex<TaskRepo>, MoodTracker, speech) + refresh()
  commands.rs     list_tasks, add_task, toggle_task, delete_task, get_mascot_state
  background.rs   60 s loop: toasts, tooltip, tasks-changed
ui/               Svelte 5 + TypeScript + Vite
  src/lib/api.ts  typed invoke() wrappers
  src/lib/duck.ts pixel duck sprites: palette, body generator, per-mood face stamps
  src/components/ Mascot (renders the duck), SpeechBubble, AddTask, TaskList
```

Data flow: every mutation and every background tick calls `state::refresh`,
which recomputes the mood, updates the tray tooltip and emits `tasks-changed`.
The UI listens for that event and re-fetches `list_tasks` + `get_mascot_state`.

## Decisions and deviations from the handoff

- **Positioner: `TrayCenter`, not `TrayBottomRight`.** In
  `tauri-plugin-positioner` 2.4, `TrayBottomRight` places the window *below* the
  icon, which is off-screen with the usual bottom taskbar. `TrayCenter` places it
  above the icon (below if there is no room), and `move_window_constrained` keeps
  it on the monitor.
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
- **Blur handling:** focus loss is debounced (150 ms, then re-checked) so a
  brief focus blip doesn't destroy the window. Clicking the tray icon while the
  window is open closes the window on blur, and Windows then delivers the click.
  A 400 ms guard makes that click count as "close" instead of reopening the
  window.
- **Transparent, floating window.** The window is undecorated, `transparent`,
  has `shadow(false)` (otherwise Windows adds a 1px border and rounded corners)
  and an alpha-0 background, which is what makes the WebView2 layer transparent.
  `no_redirection_bitmap` avoids a white flash. Only the duck and the pixel cards
  are drawn. The window is still a rectangle for input, so clicks on the
  see-through gaps go to the app, not to what's behind it.
- **Pixel style.** The duck is a 22×23 sprite: the round body is generated, then
  per-mood eyes, brows, tears, sweat, sparkle and Z's are stamped on as small
  pixel grids (`ui/src/lib/duck.ts`). It's rendered as SVG rects with
  `shape-rendering: crispEdges`, and it animates in whole-pixel `steps()`:
  bobbing, hopping when alert, shaking when desperate, beak flapping while
  talking. The cards use notched box-shadow outlines with hard drop shadows. The
  font is Pixelify Sans (OFL), bundled through `@fontsource`, so nothing is
  fetched at runtime.
- **Window lifecycle: create/destroy, not hide/show.** Debug builds log
  `mascot window ready in N ms` on every open. The time from tray click to a
  loaded page **has not been measured yet** (see "Still to verify"). If it is
  above ~400 ms, switch to hide/show and record that here.
- **Notifications in dev** show "Windows PowerShell" as the sender. Per the
  Tauri docs, the app name and icon only appear for an installed app.
- **CSP is `null`.** The app loads only bundled local content, and a strict CSP
  that also works with Vite's dev server needs testing. Listed under next steps.
- Tauri **3.0 alphas** are on crates.io. The app stays on Tauri 2 (2.13) as the
  handoff specifies.

## Baseline

Release build (`tauri build --no-bundle`), idle in the tray with no window open,
measured with `Get-Process` 20 s after start on Windows 11:

| Metric | Value |
|---|---|
| Executable size | 4.6 MB |
| Working set | 28.3 MB |
| Private bytes | 5.3 MB |
| WebView2 child processes | 0 (none until the window opens) |

Task Manager's "Memory" column (private working set) should fall between those
two numbers. Re-check it there and update this table.

## Verified so far

- `cargo test -p core`: 32 tests pass (stats boundaries at now, 15 min, 2 h
  and local midnight, every mood and the priority order, hysteresis, speech, and
  the repo including persistence across reopen).
- `crates/core` has no `tauri` dependency.
- Start-up creates no mascot window. Enumerating the process's windows shows
  only the tray's hidden window and Tao's 16×16 event target. It also creates
  `tasks.db`.
- The transparent window renders over the desktop as intended (checked with a
  temporary local build that opened the window at launch).
- A task inserted with a due time 10 min ahead was notified on the next tick:
  `show()` returned OK and `notified_at` was set, so it can't fire twice.
- All six duck moods render (checked in a browser with a mocked Tauri bridge).

## Still to verify by hand

These need real clicks on the tray icon:

- [ ] Left-click opens the window just above the tray, and clicking elsewhere closes it.
- [ ] Clicking the icon while the window is open closes it (and doesn't reopen it).
- [ ] The `datetime-local` picker popup doesn't close the window.
- [ ] A task due in 10 min turns the mascot **Alert**, and one toast arrives within 60 s.
- [ ] 3 past-due tasks turn it **Desperate**. Completing 2 → **Worried** (after the 30 s hold). Completing the last → **Happy**/**Proud**.
- [ ] Quit exits the app. Closing the window doesn't.
- [ ] Window open time from the `mascot window ready in N ms` log (target < ~400 ms).

## Next steps (not in the MVP)

- **Providers:** `trait Provider { async fn pull(cursor); async fn push(change) }`
  for Google Calendar (OAuth PKCE + `syncToken`), Microsoft Graph (delta
  queries), Notion and ICS/CalDAV. Tokens go in Windows Credential Manager via
  `keyring`. `source` and `external_id` are already in the schema.
- **Rive:** replace `Mascot.svelte` with a `.riv` state machine driven by the
  same `mood` and `speaking` inputs.
- **AI speech:** `LlmSpeech: SpeechGenerator`. The mood stays deterministic and
  the LLM only writes the line.
- Strict CSP, single-instance guard, autostart, updater (Tauri updater or
  Velopack), signed installer.
- Editing tasks (title and due date), notes in the UI, recurring tasks.
