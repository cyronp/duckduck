import { lang, t } from './i18n.svelte';

export type Tone = 'overdue' | 'soon' | 'later';

const MIN = 60_000;
const SOON = 2 * 60 * MIN;

function span(mins: number): string {
  if (mins < 60) return `${mins} min`;
  if (mins < 24 * 60) return `${Math.floor(mins / 60)} h`;
  return `${Math.floor(mins / (24 * 60))} d`;
}

/** "just now", "5 min ago", "2 h ago", ... for a past time. */
export function timeAgo(iso: string, now: number): string {
  const mins = Math.round(Math.max(0, now - Date.parse(iso)) / MIN);
  return mins < 1 ? t('time.justNow') : t('time.ago', { span: span(mins) });
}

const DAY_ONLY = /^\d{4}-\d{2}-\d{2}$/;
const pad = (n: number) => String(n).padStart(2, '0');

/** Whether a Notion date is a day without a time (`2026-12-03`). */
export const isDayOnly = (date: string) => DAY_ONLY.test(date);

/**
 * A date for reading, in the page's language: "Thu 3 Dec, 18:00", or "Thu 3 Dec" for a Notion day
 * without a time. The year shows when it isn't this year's.
 */
export function formatDate(date: string): string {
  const dayOnly = isDayOnly(date);
  // `new Date('2026-12-03')` would be UTC midnight; a Notion day is local.
  const d = dayOnly ? new Date(`${date}T00:00`) : new Date(date);
  if (Number.isNaN(d.getTime())) return date;
  const sameYear = d.getFullYear() === new Date().getFullYear();
  const day = d.toLocaleDateString(lang() === 'pt-BR' ? 'pt-BR' : 'en-GB', {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    year: sameYear ? undefined : 'numeric',
  });
  return dayOnly ? day : `${day}, ${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

/** A `datetime-local` input's value ("2026-12-03T14:30", local time) for an RFC 3339 time. */
export function toLocalInput(iso: string | null): string {
  if (!iso) return '';
  const d = new Date(iso);
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

/** RFC 3339 (UTC) for a `datetime-local` input's value, or null when it's empty. */
export function fromLocalInput(value: string): string | null {
  // A date-time string without an offset parses as local time.
  return value ? new Date(value).toISOString() : null;
}

/**
 * A Notion date for a `date` input ("2026-12-03") or, with a time, a
 * `datetime-local` input ("2026-12-03T14:30").
 */
export function notionToInput(date: string): string {
  return isDayOnly(date) ? date : toLocalInput(date);
}

/** A Notion date from an input's value: the day as is, or the local time with its offset. */
export function inputToNotion(value: string): string {
  if (isDayOnly(value)) return value;
  const offset = -new Date(value).getTimezoneOffset();
  const sign = offset < 0 ? '-' : '+';
  const abs = Math.abs(offset);
  return `${value}:00${sign}${pad(Math.floor(abs / 60))}:${pad(abs % 60)}`;
}

/** "in 40 min", "2 h overdue", ... relative to `now` (ms since epoch). */
export function relativeDue(dueIso: string, now: number): { text: string; tone: Tone } {
  const diff = Date.parse(dueIso) - now;
  const mins = Math.round(Math.abs(diff) / MIN);
  if (diff < 0) {
    return { text: mins < 1 ? t('time.dueNow') : t('time.overdue', { span: span(mins) }), tone: 'overdue' };
  }
  return {
    text: mins < 1 ? t('time.dueNow') : t('time.in', { span: span(mins) }),
    tone: diff <= SOON ? 'soon' : 'later',
  };
}
