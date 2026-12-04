// Typed wrappers around the Tauri commands. Mirrors src-tauri/src/commands.rs.
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export type Mood = 'happy' | 'proud' | 'alert' | 'worried' | 'desperate' | 'sleeping';

export interface Task {
  id: string;
  title: string;
  /** The description. */
  notes: string | null;
  /** RFC 3339, UTC. */
  start_at: string | null;
  due_at: string | null;
  completed_at: string | null;
  created_at: string;
  notified_at: string | null;
  source: string;
  external_id: string | null;
  /** All of a Notion page's properties; null for local tasks. */
  properties: Field[] | null;
}

/** A select, multi-select or status option. `color` is Notion's color name. */
export interface Choice {
  id: string;
  name: string;
  color: string;
}

/** `start`/`end` as Notion writes them: `2026-12-03`, or RFC 3339 with a time. */
export interface DateRange {
  start: string;
  end: string | null;
}

/** What the app uses a Notion property for. */
export type Role = 'title' | 'description' | 'start' | 'due' | 'done';

/** A property's value, tagged with its Notion type. Mirrors crates/notion/src/fields.rs. */
export type FieldValue =
  | { type: 'title' | 'rich_text'; text: string }
  | { type: 'number'; number: number | null }
  | { type: 'select' | 'status'; option: Choice | null }
  | { type: 'multi_select'; options: Choice[] }
  | { type: 'date'; date: DateRange | null }
  | { type: 'checkbox'; checked: boolean }
  | { type: 'url' | 'email' | 'phone_number'; text: string | null }
  /** Only shown: people, relations, files, ids. */
  | { type: 'other'; text: string };

/** One property of a Notion page. */
export type Field = FieldValue & {
  name: string;
  role: Role | null;
  /** False for what Notion computes, and for people, relations and files. */
  editable: boolean;
};

export interface Stats {
  pending: number;
  overdue: number;
  due_soon: number;
  done_today: number;
  is_night: boolean;
}

export interface MascotState {
  mood: Mood;
  speech: string;
  stats: Stats;
  /** Announcing a reminder nobody has seen yet: the duck doesn't nap until it's pointed at. */
  pinned: boolean;
}

export const listTasks = () => invoke<Task[]>('list_tasks');

/** A local task's editable fields. Dates are RFC 3339 (e.g. from `Date.toISOString()`). */
export interface TaskInput {
  title: string;
  notes: string | null;
  start_at: string | null;
  due_at: string | null;
}

export const addTask = (input: TaskInput) => invoke<Task>('add_task', { ...input });

/** Replaces a local task's title, description and dates. */
export const updateTask = (id: string, input: TaskInput) =>
  invoke<Task>('update_task', { id, ...input });

/** Saves edited fields of a Notion task to its page (and then here). */
export const editNotionTask = (id: string, edits: Field[]) =>
  invoke<Task>('edit_notion_task', { id, edits });

/** The options of the select, multi-select and status properties of the database task `id` comes from, by name. */
export const notionOptions = (id: string) => invoke<Record<string, Choice[]>>('notion_options', { id });

/** For a synced task, checks it off at its source too (e.g. in Notion). */
export const toggleTask = (id: string) => invoke<Task>('toggle_task', { id });

export const deleteTask = (id: string) => invoke<void>('delete_task', { id });

export const getMascotState = () => invoke<MascotState>('get_mascot_state');

/** Fires after any change, and once a minute from the background loop. */
export const onTasksChanged = (cb: () => void): Promise<UnlistenFn> =>
  listen('tasks-changed', () => cb());

/**
 * Opens the task panel window just above `anchorTop`, the duck's top edge
 * within the duck widget, in CSS px.
 */
export const openPanel = (anchorTop: number) => invoke<void>('open_panel', { anchor_top: anchorTop });

export const closePanel = () => invoke<void>('close_panel');

/** Fires with `true` when the task panel opens and `false` when it closes. */
export const onPanelChanged = (cb: (open: boolean) => void): Promise<UnlistenFn> =>
  listen<boolean>('panel-changed', (event) => cb(event.payload));

/** Closes the widget; the app keeps running in the tray. */
export const closeWidget = () => invoke<void>('close_widget');

/**
 * Hides the duck for a nap, once it has ducked under the taskbar. Resolves
 * false when it can't nap now (the task panel is open).
 */
export const goAway = () => invoke<boolean>('go_away');

/** Fires on the duck page when a reminder or the tray brings it back from a nap. */
export const onDuckReturned = (cb: () => void): Promise<UnlistenFn> =>
  listen('duck-returned', () => cb());

/** The announced reminder was seen: the duck may nap again. */
export const seeReminder = () => invoke<void>('see_reminder');

/**
 * Tasks from another source than `local` are changed at their source: edits
 * and checking off are written there first. They can't be deleted here.
 */
export const isSynced = (task: Task) => task.source !== 'local';

/** Opens a synced task's page (e.g. in Notion). */
export const openTaskSource = (id: string) => invoke<void>('open_task_source', { id });

/** A Notion database's icon: an emoji, or a picture's link. */
export type NotionIcon = { kind: 'emoji'; value: string } | { kind: 'image'; value: string };

/** One connected Notion database. */
export interface NotionConnection {
  /** The database's id. */
  id: string;
  title: string;
  icon: NotionIcon | null;
  syncing: boolean;
  /** RFC 3339, UTC. */
  last_sync: string | null;
  last_error: string | null;
  /** The properties the last sync read due dates and "done" from. */
  due_property: string | null;
  done_property: string | null;
  /** Its tasks here: still open, of those past due, and done. */
  open_tasks: number;
  overdue_tasks: number;
  done_tasks: number;
}

export interface NotionStatus {
  connections: NotionConnection[];
  /** Whether any database is syncing. */
  syncing: boolean;
}

export const notionStatus = () => invoke<NotionStatus>('notion_status');

/**
 * Connects a database (`database` is its link or id) and syncs it. With an
 * empty `token`, `reuse` names a connected database whose secret to use.
 */
export const connectNotion = (token: string, database: string, reuse: string | null = null) =>
  invoke<NotionStatus>('connect_notion', { token, database, reuse });

/** Forgets a connected database and removes its tasks here. */
export const disconnectNotion = (id: string) => invoke<NotionStatus>('disconnect_notion', { id });

/** Opens a connected database in Notion. */
export const openNotionDatabase = (id: string) => invoke<void>('open_notion_database', { id });

/** Syncs every connected database. */
export const syncNotion = () => invoke<NotionStatus>('sync_notion');

/** Fires whenever the Notion status changes (sync start and end, connect, disconnect). */
export const onNotionChanged = (cb: (status: NotionStatus) => void): Promise<UnlistenFn> =>
  listen<NotionStatus>('notion-changed', (event) => cb(event.payload));

export interface Stage {
  /** Width of the work area the duck can walk along, in logical px. */
  width: number;
  /** Width of the compact widget, in logical px. */
  widget_width: number;
  /** Current left edge of the compact widget within the work area. */
  x: number;
  /** How far above the taskbar the widget hangs (0 when the duck stands on it). */
  lift: number;
}

export const getStage = () => invoke<Stage>('get_stage');

/** Moves the compact widget along the taskbar; resolves with the clamped x. */
export const moveWidget = (x: number) => invoke<number>('move_widget', { x });

/** Where the widget ended up after a move, in logical px. */
export interface Placed {
  x: number;
  lift: number;
}

/** Moves the widget anywhere: left edge at `x`, `lift` px above the taskbar. */
export const dragWidget = (x: number, lift: number) => invoke<Placed>('drag_widget', { x, lift });

export interface Settings {
  /** `en` or `pt-BR`. */
  language: string;
  /** Whether the app opens when you sign in. */
  autostart: boolean;
  /** How the task panel lays out the list. */
  task_view: TaskView;
  /** After how many minutes without interaction the duck naps; 0 never. One of IDLE_CHOICES. */
  idle_minutes: number;
  /** Whether the duck has already said where it goes when it naps. */
  nap_explained: boolean;
  /** Minutes before a due date to remind, largest first; from REMINDER_CHOICES. */
  reminders: number[];
}

/** The nap delays the settings offer, in minutes; 0 is never. */
export const IDLE_CHOICES = [0, 5, 10, 15, 30];

/** How long before a due date a reminder can go off, in minutes. */
export const REMINDER_CHOICES = [1440, 120, 60, 30, 15];

/** Sets after how many minutes without interaction the duck naps (0: never). */
export const setIdleMinutes = (minutes: number) => invoke<Settings>('set_idle_minutes', { minutes });

/** Sets how long before a due date reminders go off, in minutes; empty for none. */
export const setReminders = (minutes: number[]) => invoke<Settings>('set_reminders', { minutes });

/** How the task panel lays out the list. */
export type TaskView = 'grouped' | 'filters' | 'agenda';

/** Ends the first-run onboarding: closes it for good and brings the duck out. */
export const finishOnboarding = () => invoke<void>('finish_onboarding');

/** Switches how the task panel lays out the list. */
export const setTaskView = (view: TaskView) => invoke<Settings>('set_task_view', { view });

export const getSettings = () => invoke<Settings>('get_settings');

/** Switches the language of the duck, the panel and the tray. */
export const setLanguage = (language: string) => invoke<Settings>('set_language', { language });

/** Turns opening the app at login on or off. */
export const setAutostart = (enabled: boolean) => invoke<Settings>('set_autostart', { enabled });

/** Fires in both windows whenever a setting changes. */
export const onSettingsChanged = (cb: (settings: Settings) => void): Promise<UnlistenFn> =>
  listen<Settings>('settings-changed', (event) => cb(event.payload));
