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
  return mins < 1 ? 'just now' : `${span(mins)} ago`;
}

/** "in 40 min", "2 h overdue", ... relative to `now` (ms since epoch). */
export function relativeDue(dueIso: string, now: number): { text: string; tone: Tone } {
  const diff = Date.parse(dueIso) - now;
  const mins = Math.round(Math.abs(diff) / MIN);
  if (diff < 0) {
    return { text: mins < 1 ? 'due now' : `${span(mins)} overdue`, tone: 'overdue' };
  }
  return { text: mins < 1 ? 'due now' : `in ${span(mins)}`, tone: diff <= SOON ? 'soon' : 'later' };
}
