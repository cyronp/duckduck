// What the task list's views share: sorting tasks by when they're due, the
// buckets the grouped view folds them into, the agenda's days, search, and
// short labels for dates.
import type { Choice, Task } from './api';
import { byRole } from './fields';
import { lang, t } from './i18n.svelte';
import { relativeDue } from './time';

/** Where a task falls, from most to least pressing. */
export type Bucket = 'overdue' | 'today' | 'week' | 'later' | 'none' | 'done';

export const BUCKETS: Bucket[] = ['overdue', 'today', 'week', 'later', 'none', 'done'];

const DAY = 24 * 60 * 60_000;

const locale = () => (lang() === 'pt-BR' ? 'pt-BR' : 'en-GB');

/** Local midnight at the start of the day `ms` falls on. */
function startOfDay(ms: number): number {
  const d = new Date(ms);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
}

/** Days from `now`'s day to `ms`'s, in local time: 0 today, 1 tomorrow, -1 yesterday. */
export function dayOffset(ms: number, now: number): number {
  // Rounding absorbs the hour a daylight saving change adds or takes away.
  return Math.round((startOfDay(ms) - startOfDay(now)) / DAY);
}

export function bucketOf(task: Task, now: number): Bucket {
  if (task.completed_at) return 'done';
  if (!task.due_at) return 'none';
  const due = Date.parse(task.due_at);
  if (due < now) return 'overdue';
  const days = dayOffset(due, now);
  if (days === 0) return 'today';
  return days <= 7 ? 'week' : 'later';
}

/** Open tasks soonest due first (no date last), then done ones, latest first. */
export function byDue(a: Task, b: Task): number {
  if (a.completed_at || b.completed_at) {
    if (!a.completed_at) return -1;
    if (!b.completed_at) return 1;
    return Date.parse(b.completed_at) - Date.parse(a.completed_at);
  }
  const dueA = a.due_at ? Date.parse(a.due_at) : Infinity;
  const dueB = b.due_at ? Date.parse(b.due_at) : Infinity;
  // Two tasks without a date give NaN, which falls through to the title.
  return dueA - dueB || a.title.localeCompare(b.title);
}

export interface Group {
  bucket: Bucket;
  tasks: Task[];
}

/** The tasks by bucket, sorted, leaving out empty buckets. */
export function groupTasks(tasks: Task[], now: number): Group[] {
  const sorted = [...tasks].sort(byDue);
  return BUCKETS.map((bucket) => ({
    bucket,
    tasks: sorted.filter((task) => bucketOf(task, now) === bucket),
  })).filter((group) => group.tasks.length > 0);
}

/**
 * A due time in a few characters: "2 h overdue" or "in 40 min" until the end
 * of today, then the weekday ("Thu") for the coming week, then the day ("14 Dec").
 */
export function shortDue(dueIso: string, now: number): string {
  const due = Date.parse(dueIso);
  const days = dayOffset(due, now);
  if (due < now || days === 0) return relativeDue(dueIso, now).text;
  const options: Intl.DateTimeFormatOptions =
    days <= 6 ? { weekday: 'short' } : { day: 'numeric', month: 'short' };
  return new Date(due).toLocaleDateString(locale(), options);
}

/**
 * The time of day a task is due ("14:40"), or '' for a Notion day without a
 * time, which the sync makes due at 23:59.
 */
export function clockTime(iso: string): string {
  const d = new Date(iso);
  if (d.getHours() === 23 && d.getMinutes() === 59) return '';
  return timeOfDay(d.getTime());
}

/** "14:40", in the page's language. */
export function timeOfDay(ms: number): string {
  return new Date(ms).toLocaleTimeString(locale(), { hour: '2-digit', minute: '2-digit' });
}

/** A synced task's status in its source (a Notion status or select), for a chip. */
export function sourceStatus(task: Task): Choice | null {
  const field = byRole(task, 'done');
  if (field && (field.type === 'status' || field.type === 'select')) return field.option;
  return null;
}

/** Whether the title or description holds `query`, ignoring case. */
export function matches(task: Task, query: string): boolean {
  const q = query.trim().toLocaleLowerCase();
  if (!q) return true;
  return (
    task.title.toLocaleLowerCase().includes(q) ||
    (task.notes ?? '').toLocaleLowerCase().includes(q)
  );
}

export interface AgendaDay {
  /** Days from today. */
  offset: number;
  label: string;
  /** The date under a named day ("Today", "Thursday"); empty when the label is the date. */
  sub: string;
  tasks: Task[];
}

/**
 * Open tasks with a due date by local day, from the oldest overdue one on,
 * soonest first in each. Today is always there, for the "now" line.
 */
export function agendaDays(tasks: Task[], now: number): AgendaDay[] {
  const days = new Map<number, Task[]>([[0, []]]);
  for (const task of [...tasks].sort(byDue)) {
    if (task.completed_at || !task.due_at) continue;
    const offset = dayOffset(Date.parse(task.due_at), now);
    const list = days.get(offset);
    if (list) list.push(task);
    else days.set(offset, [task]);
  }
  return [...days.entries()]
    .sort(([a], [b]) => a - b)
    .map(([offset, list]) => ({ offset, tasks: list, ...dayLabel(offset, now) }));
}

function dayLabel(offset: number, now: number): { label: string; sub: string } {
  // Noon, so that adding whole days never lands on the wrong side of midnight.
  const day = new Date(startOfDay(now) + offset * DAY + DAY / 2);
  const date = day.toLocaleDateString(locale(), { day: 'numeric', month: 'short' });
  const named =
    offset === -1 ? t('agenda.yesterday')
    : offset === 0 ? t('agenda.today')
    : offset === 1 ? t('agenda.tomorrow')
    : null;
  if (named) {
    return { label: named, sub: `${day.toLocaleDateString(locale(), { weekday: 'short' })} ${date}` };
  }
  if (Math.abs(offset) <= 6) {
    return { label: day.toLocaleDateString(locale(), { weekday: 'long' }), sub: date };
  }
  return { label: day.toLocaleDateString(locale(), { weekday: 'short', day: 'numeric', month: 'short' }), sub: '' };
}
