// Helpers for a task's details: its status badge, Notion's option colors,
// which of a Notion task's fields go where, and editing them.
import type { Choice, Field, Role, Task } from './api';
import { t } from './i18n.svelte';
import { inputToNotion, isDayOnly, notionToInput, relativeDue } from './time';

/** Notion's option colors, as [background, text], toned for the pixel cards. */
const COLORS: Record<string, [string, string]> = {
  default: ['#efe6d6', '#3a2a22'],
  gray: ['#e2ddd6', '#4a4038'],
  brown: ['#ecd9c6', '#6b4426'],
  orange: ['#ffd9a1', '#8a4b00'],
  yellow: ['#ffe98a', '#6b5400'],
  green: ['#c9efcb', '#1d5e22'],
  blue: ['#cfe3ff', '#1c4a8a'],
  purple: ['#e5d6ff', '#4f2a8a'],
  pink: ['#ffd6ea', '#8a1f55'],
  red: ['#ffc9c2', '#8f1d14'],
};

/** Inline style for a chip in a Notion option color. */
export function chipStyle(color: string): string {
  const [bg, fg] = COLORS[color.replace(/_background$/, '')] ?? COLORS.default;
  return `background: ${bg}; color: ${fg}`;
}

export interface Badge {
  label: string;
  color: string;
}

/**
 * The task's status: a Notion task's status option as it is in Notion, else
 * worked out from whether it's done and when it's due.
 */
export function statusBadge(task: Task, now: number): Badge {
  const status = byRole(task, 'done');
  if (status?.type === 'status' && status.option) {
    return { label: status.option.name, color: status.option.color };
  }
  if (task.completed_at) return { label: t('status.done'), color: 'green' };
  if (task.due_at) {
    const { tone } = relativeDue(task.due_at, now);
    if (tone === 'overdue') return { label: t('status.overdue'), color: 'red' };
    if (tone === 'soon') return { label: t('status.dueSoon'), color: 'orange' };
  }
  return { label: t('status.todo'), color: 'default' };
}

export function byRole(task: Task, role: Role): Field | undefined {
  return task.properties?.find((f) => f.role === role);
}

/** The order roles are shown and edited in; fields without a role come after. */
const ROLE_ORDER: (Role | null)[] = ['title', 'done', 'start', 'due', 'description', null];

export function sortFields(fields: Field[]): Field[] {
  return [...fields].sort((a, b) => ROLE_ORDER.indexOf(a.role) - ROLE_ORDER.indexOf(b.role));
}

/**
 * The fields shown as label/value rows in the detail view: everything but the
 * title and description (shown on their own) and the status the badge shows.
 */
export function detailRows(task: Task): Field[] {
  return sortFields(task.properties ?? []).filter(
    (f) => f.role !== 'title' && f.role !== 'description' && !(f.role === 'done' && f.type === 'status'),
  );
}

/**
 * A field as the edit form holds it: plain input values, whatever its type.
 * Comparing drafts tells what changed without Notion's formats getting in
 * the way (a time Notion wrote with milliseconds reads back the same).
 */
export interface Draft {
  /** Text, url, email, phone, and numbers (as typed). */
  text: string;
  /** A select's or status's option id; '' for none. */
  id: string;
  /** A multi-select's option ids. */
  ids: string[];
  /** Date inputs' values: "2026-12-03", or "2026-12-03T14:30" with a time. */
  start: string;
  end: string;
  time: boolean;
  range: boolean;
  checked: boolean;
}

export function toDraft(field: Field): Draft {
  const draft: Draft = { text: '', id: '', ids: [], start: '', end: '', time: false, range: false, checked: false };
  switch (field.type) {
    case 'number':
      return { ...draft, text: field.number === null ? '' : String(field.number) };
    case 'select':
    case 'status':
      return { ...draft, id: field.option?.id ?? '' };
    case 'multi_select':
      return { ...draft, ids: field.options.map((o) => o.id) };
    case 'date':
      if (!field.date) return draft;
      return {
        ...draft,
        start: notionToInput(field.date.start),
        end: field.date.end ? notionToInput(field.date.end) : '',
        time: !isDayOnly(field.date.start),
        range: field.date.end !== null,
      };
    case 'checkbox':
      return { ...draft, checked: field.checked };
    default:
      return { ...draft, text: field.text ?? '' };
  }
}

/**
 * The options to pick from for a select, multi-select or status: the
 * database's, plus any the field has that the list doesn't (yet).
 */
export function choicesFor(field: Field, options: Choice[]): Choice[] {
  const current =
    field.type === 'select' || field.type === 'status'
      ? field.option
        ? [field.option]
        : []
      : field.type === 'multi_select'
        ? field.options
        : [];
  return [...options, ...current.filter((c) => !options.some((o) => o.id === c.id))];
}

/** The field with the draft's values. Throws on a number that isn't one. */
export function fromDraft(field: Field, draft: Draft, options: Choice[]): Field {
  const choices = choicesFor(field, options);
  const find = (id: string) => choices.find((c) => c.id === id) ?? null;
  switch (field.type) {
    case 'title':
    case 'rich_text':
      return { ...field, text: draft.text };
    case 'url':
    case 'email':
    case 'phone_number':
      return { ...field, text: draft.text.trim() || null };
    case 'number': {
      const text = draft.text.trim().replace(',', '.');
      const number = text === '' ? null : Number(text);
      if (number !== null && !Number.isFinite(number)) throw new Error(t('field.notANumber', { name: field.name }));
      return { ...field, number };
    }
    case 'select':
    case 'status':
      return { ...field, option: find(draft.id) };
    case 'multi_select':
      return { ...field, options: draft.ids.map(find).filter((c) => c !== null) };
    case 'date':
      return {
        ...field,
        date: draft.start
          ? {
              start: inputToNotion(draft.start),
              end: draft.range && draft.end ? inputToNotion(draft.end) : null,
            }
          : null,
      };
    case 'checkbox':
      return { ...field, checked: draft.checked };
    default:
      return field;
  }
}

/** Whether a field has nothing in it, so the read view can show a dash. */
export function isEmpty(field: Field): boolean {
  switch (field.type) {
    case 'number':
      return field.number === null;
    case 'select':
    case 'status':
      return field.option === null;
    case 'multi_select':
      return field.options.length === 0;
    case 'date':
      return field.date === null;
    case 'checkbox':
      return false;
    default:
      return !field.text;
  }
}
