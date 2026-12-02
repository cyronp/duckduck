// Typed wrappers around the Tauri commands. Mirrors src-tauri/src/commands.rs.
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export type Mood = 'happy' | 'proud' | 'alert' | 'worried' | 'desperate' | 'sleeping';

export interface Task {
  id: string;
  title: string;
  notes: string | null;
  /** RFC 3339, UTC. */
  due_at: string | null;
  completed_at: string | null;
  created_at: string;
  notified_at: string | null;
  source: string;
  external_id: string | null;
}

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
}

export const listTasks = () => invoke<Task[]>('list_tasks');

/** `due_at` is an RFC 3339 string (e.g. from `Date.toISOString()`). */
export const addTask = (title: string, due_at?: string | null) =>
  invoke<Task>('add_task', { title, due_at: due_at ?? null });

export const toggleTask = (id: string) => invoke<Task>('toggle_task', { id });

export const deleteTask = (id: string) => invoke<void>('delete_task', { id });

export const getMascotState = () => invoke<MascotState>('get_mascot_state');

/** Fires after any change, and once a minute from the background loop. */
export const onTasksChanged = (cb: () => void): Promise<UnlistenFn> =>
  listen('tasks-changed', () => cb());

/**
 * Opens the task panel window just above the chatbox. `bubbleTop` is the
 * chatbox's top edge within the duck widget, in CSS px.
 */
export const openPanel = (bubbleTop: number) => invoke<void>('open_panel', { bubble_top: bubbleTop });

export const closePanel = () => invoke<void>('close_panel');

/** Fires with `true` when the task panel opens and `false` when it closes. */
export const onPanelChanged = (cb: (open: boolean) => void): Promise<UnlistenFn> =>
  listen<boolean>('panel-changed', (event) => cb(event.payload));

/** Closes the widget; the app keeps running in the tray. */
export const closeWidget = () => invoke<void>('close_widget');

/** Tasks from another source than `local` are read-only in the app. */
export const isSynced = (task: Task) => task.source !== 'local';

/** Opens a synced task's page (e.g. in Notion). */
export const openTaskSource = (id: string) => invoke<void>('open_task_source', { id });

export interface NotionStatus {
  connected: boolean;
  database_title: string | null;
  syncing: boolean;
  /** RFC 3339, UTC. */
  last_sync: string | null;
  last_error: string | null;
  /** The properties the last sync read due dates and "done" from. */
  due_property: string | null;
  done_property: string | null;
}

export const notionStatus = () => invoke<NotionStatus>('notion_status');

/** `database` is a link to the Notion database, or its id. Syncs once connected. */
export const connectNotion = (token: string, database: string) =>
  invoke<NotionStatus>('connect_notion', { token, database });

export const disconnectNotion = () => invoke<NotionStatus>('disconnect_notion');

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
}

export const getStage = () => invoke<Stage>('get_stage');

/** Moves the compact widget along the taskbar; resolves with the clamped x. */
export const moveWidget = (x: number) => invoke<number>('move_widget', { x });
