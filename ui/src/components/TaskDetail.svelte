<script lang="ts">
  // A task's full view: status, title, dates, description and, for a Notion
  // task, all of its page's properties.
  import { isSynced, type Task } from '../lib/api';
  import { chipStyle, detailRows, statusBadge } from '../lib/fields';
  import { formatDate, relativeDue } from '../lib/time';
  import FieldView from './FieldView.svelte';
  import NotionIcon from './NotionIcon.svelte';
  import { t } from '../lib/i18n.svelte';

  let {
    task,
    now,
    onBack,
    onEdit,
    onToggle,
    onDelete,
    onOpen,
  }: {
    task: Task;
    now: number;
    onBack: () => void;
    onEdit: () => void;
    /** Resolves false if the task couldn't be changed. */
    onToggle: (id: string) => Promise<boolean>;
    onDelete: (id: string) => void;
    /** Opens a synced task where it came from. */
    onOpen: (id: string) => void;
  } = $props();

  const synced = $derived(isSynced(task));
  const done = $derived(task.completed_at !== null);
  const badge = $derived(statusBadge(task, now));
  const due = $derived(!done && task.due_at ? relativeDue(task.due_at, now) : null);

  let busy = $state(false);
  let confirming = $state(false);
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;

  async function toggle(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    busy = true;
    const ok = await onToggle(task.id);
    busy = false;
    if (!ok) input.checked = done;
  }

  // The first click asks; a second one within 3 s deletes.
  function remove() {
    clearTimeout(confirmTimer);
    if (confirming) return onDelete(task.id);
    confirming = true;
    confirmTimer = setTimeout(() => (confirming = false), 3000);
  }
</script>

<header>
  <button class="btn quiet" onclick={onBack}>{t('common.back')}</button>
  <div class="header-actions">
    {#if synced}
      <button class="btn quiet icon-btn" onclick={() => onOpen(task.id)} title={t('detail.openNotion')} aria-label={t('detail.openNotion')}>
        <NotionIcon size={16} />
      </button>
    {/if}
    <button class="btn quiet" onclick={onEdit}>{t('common.edit')}</button>
  </div>
</header>

<div class="body">
  <div class="badges">
    <span class="chip status" style={chipStyle(badge.color)}>{badge.label}</span>
    {#if due}<span class="chip due {due.tone}">{due.text}</span>{/if}
  </div>

  <h3 class:done>{task.title}</h3>

  <dl>
    {#if synced}
      {#each detailRows(task) as field (field.name)}
        <dt>{field.name}</dt>
        <dd><FieldView {field} /></dd>
      {/each}
    {:else}
      <dt>{t('detail.start')}</dt>
      <dd>{#if task.start_at}{formatDate(task.start_at)}{:else}<span class="none">—</span>{/if}</dd>
      <dt>{t('detail.due')}</dt>
      <dd>{#if task.due_at}{formatDate(task.due_at)}{:else}<span class="none">—</span>{/if}</dd>
      <dt>{t('detail.added')}</dt>
      <dd>{formatDate(task.created_at)}</dd>
    {/if}
    {#if task.completed_at}
      <dt>{t('detail.done')}</dt>
      <dd title={synced ? t('detail.doneHint') : undefined}>
        {formatDate(task.completed_at)}
      </dd>
    {/if}
  </dl>

  {#if task.notes}
    <section>
      <h4>{t('detail.description')}</h4>
      <p class="notes">{task.notes}</p>
    </section>
  {/if}
</div>

<footer>
  <label class="done-toggle">
    <input type="checkbox" checked={done} disabled={busy} onchange={toggle} />
    {t('detail.done')}
  </label>
  {#if !synced}
    <button class="btn quiet delete" class:confirming onclick={remove}>
      {confirming ? t('detail.reallyDelete') : t('detail.delete')}
    </button>
  {/if}
</footer>

<style>
  header {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-bottom: 2px solid var(--paper-2);
  }
  .header-actions {
    display: flex;
    gap: 10px;
  }
  header .btn {
    font-size: 13px;
    padding: 2px 10px;
  }
  .header-actions .icon-btn {
    display: grid;
    place-items: center;
    padding: 2px 6px;
  }

  .body {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
    font-size: 13px;
  }
  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .status {
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .due {
    background: var(--paper-2);
    color: var(--muted);
  }
  .due.soon {
    background: #ffd9a1;
    color: #8a4b00;
  }
  .due.overdue {
    background: #ffb3aa;
    color: #8f1d14;
  }
  h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    line-height: 1.25;
    overflow-wrap: anywhere;
    user-select: text;
  }
  h3.done {
    color: var(--muted);
    text-decoration: line-through;
  }
  dl {
    display: grid;
    grid-template-columns: minmax(60px, auto) 1fr;
    gap: 6px 12px;
    margin: 0;
  }
  dt {
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 120px;
  }
  dd {
    margin: 0;
    min-width: 0;
  }
  .none {
    color: var(--muted);
  }
  section {
    border-top: 2px dashed var(--paper-2);
    padding-top: 8px;
  }
  h4 {
    margin: 0 0 4px;
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    color: var(--muted);
  }
  .notes {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
  }

  footer {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 10px 10px;
    border-top: 2px solid var(--paper-2);
  }
  .done-toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    cursor: pointer;
  }
  .delete {
    font-size: 13px;
    padding: 2px 10px;
  }
  .delete.confirming {
    background: #ff4f5e;
    color: #fff;
    --btn-shade: #c9303d;
  }
</style>
