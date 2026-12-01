# Task Mascot

A Windows desktop widget: a pixel-art duck that sits on top of the taskbar
and keeps an eye on your tasks. It tells you what's coming up or overdue, and
its mood follows the state of your list. Press **Tasks** and your tasks open on
floating cards above it.

This is the **MVP**: local tasks only, template speech, a pixel duck drawn in SVG.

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

On launch the duck appears in the bottom-right corner, right on the taskbar,
and stays there (always on top). It starts compact: just the duck and its
speech bubble.

- **Tasks** (in the bubble) expands the widget upward to show the new-task form
  and the list. **Hide** or `Esc` collapses it again.
- **x** (top-right of the bubble) closes the widget. The app keeps running in
  the tray.
- **Tray icon:** left-click toggles the widget. Right-click opens a menu with
  **Show duck** and **Quit**.

Tasks are stored in `%APPDATA%\com.taskmascot.desktop\tasks.db`.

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
  tray.rs         tray icon, Show/Quit menu, click → toggle widget, tooltip
  window.rs       the widget: built at startup, anchored to the work area, compact/expanded
  state.rs        AppState (Mutex<TaskRepo>, MoodTracker, speech) + refresh()
  commands.rs     task commands, get_mascot_state, set_expanded, close_widget
  background.rs   60 s loop: toasts, tooltip, tasks-changed, re-anchor widget
ui/               Svelte 5 + TypeScript + Vite
  src/lib/api.ts  typed invoke() wrappers
  src/lib/duck.ts pixel duck sprites: palette, body generator, per-mood face stamps
  src/components/ Mascot (renders the duck), SpeechBubble, AddTask, TaskList
```

Data flow: every mutation and every background tick calls `state::refresh`,
which recomputes the mood, updates the tray tooltip and emits `tasks-changed`.
The UI listens for that event and re-fetches `list_tasks` + `get_mascot_state`.

## Decisions and deviations from the handoff

- **An always-on widget instead of a popup (changes §5.6).** The handoff had
  the window open on a tray click and close when it lost focus. Now it opens at
  startup without taking focus and stays open. It's always on top and anchored
  so its bottom-right corner sits on the bottom-right of the primary monitor's
  **work area** (`Monitor::work_area`), i.e. directly on a bottom taskbar, 8 px
  from the right edge. It's 190 px tall when compact. **Tasks** calls
  `set_expanded`, which grows it to 540 px upward. The UI resizes the window
  before showing the panel and hides the panel before shrinking. The 60 s tick
  re-applies the position, so the widget follows taskbar and resolution
  changes. The close button destroys the window and the tray brings it back.
  The positioner plugin and the blur/reopen-guard logic were removed because
  nothing needs them now.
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
  open, the cards stack up from the duck so a short list leaves the empty space
  at the top.
- **Pixel style.** The duck is a 22×23 sprite: the round body is generated, then
  per-mood eyes, brows, tears, sweat, sparkle and Z's are stamped on as small
  pixel grids (`ui/src/lib/duck.ts`). It's rendered as SVG rects with
  `shape-rendering: crispEdges`, and it animates in whole-pixel `steps()`:
  bobbing, hopping when alert, shaking when desperate, beak flapping while
  talking. The cards use notched box-shadow outlines with hard drop shadows. The
  font is Pixelify Sans (OFL), bundled through `@fontsource`, so nothing is
  fetched at runtime.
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

| Metric | Widget open (default) | Widget closed (tray only) |
|---|---|---|
| Processes | 1 + 6 WebView2 | 1 |
| Private bytes | ~152 MB total (app 5.5 MB) | 5.3 MB |
| Working set | ~360 MB summed (shared pages counted more than once) | 28.3 MB |
| Executable size | 4.6 MB | |

Task Manager groups the WebView2 processes under the app. Its "Memory" column
(private working set) is the number to compare. Update this table with it.

## Verified so far

- `cargo test -p core`: 32 tests pass (stats boundaries at now, 15 min, 2 h
  and local midnight, every mood and the priority order, hysteresis, speech, and
  the repo including persistence across reopen).
- `crates/core` has no `tauri` dependency.
- On start-up the widget appears without taking focus, at the bottom-right of
  the work area (1920×1032 work area → window bottom at y = 1032, 8 px from the
  right edge), and the app creates `tasks.db`.
- **Tasks** grows the window upward from 190 to 540 px with the bottom edge
  fixed on the taskbar. **Hide** shrinks it back. **x** destroys the window and
  the process keeps running. These were pressed through UI Automation, without
  mouse clicks.
- The transparent window renders over the desktop as intended.
- A task inserted with a due time 10 min ahead was notified on the next tick:
  `show()` returned OK and `notified_at` was set, so it can't fire twice.
- All six duck moods render (checked in a browser with a mocked Tauri bridge).

## Still to verify by hand

- [ ] After **x**, a tray left-click (or **Show duck**) brings the widget back. Another tray click closes it.
- [ ] Typing in the new-task form works. The widget takes focus when you click into it.
- [ ] A task due in 10 min turns the duck **Alert**, and one toast arrives within 60 s.
- [ ] 3 past-due tasks turn it **Desperate**. Completing 2 → **Worried** (after the 30 s hold). Completing the last → **Happy**/**Proud**.
- [ ] **Quit** exits the app.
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
  hit-testing in the page), dragging the widget to another spot, multi-monitor
  placement.
- Strict CSP, single-instance guard, autostart, updater (Tauri updater or
  Velopack), signed installer.
- Editing tasks (title and due date), notes in the UI, recurring tasks.
