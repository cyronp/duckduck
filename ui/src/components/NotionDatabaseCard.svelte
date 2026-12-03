<script lang="ts">
  // One connected Notion database: its icon and title (which open it in
  // Notion), how many of its tasks are open, overdue and done, which
  // properties give the due date and "done", and how its last sync went.
  // Removing it asks once.
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { timeAgo } from '../lib/time';
  import NotionIcon from './NotionIcon.svelte';

  let {
    connection,
    now,
    disabled = false,
    onRemove,
  }: {
    connection: api.NotionConnection;
    now: number;
    disabled?: boolean;
    onRemove: (id: string) => void;
  } = $props();

  let confirming = $state(false);
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;

  // The first click asks; a second one within 3 s removes.
  function remove() {
    clearTimeout(confirmTimer);
    if (confirming) {
      confirming = false;
      return onRemove(connection.id);
    }
    confirming = true;
    confirmTimer = setTimeout(() => (confirming = false), 3000);
  }

  /** A property's name, or why there's none: not read yet, or not found. */
  const property = (name: string | null, missing: string) =>
    name ?? (connection.last_sync ? missing : '…');
</script>

<article class="card" class:failed={connection.last_error !== null}>
  <div class="head">
    <span class="icon" aria-hidden="true">
      {#if connection.icon?.kind === 'emoji'}
        <span class="emoji">{connection.icon.value}</span>
      {:else if connection.icon?.kind === 'image'}
        <img src={connection.icon.value} alt="" width="18" height="18" />
      {:else}
        <NotionIcon size={18} />
      {/if}
    </span>
    <button
      class="title"
      onclick={() => api.openNotionDatabase(connection.id).catch(console.error)}
      title={t('notion.openDatabase', { title: connection.title })}
    >
      <span class="name">{connection.title}</span>
      <span class="arrow" aria-hidden="true">↗</span>
    </button>
    <button class="remove" class:confirming {disabled} onclick={remove}>
      {confirming ? t('notion.reallyRemove') : t('notion.remove')}
    </button>
  </div>

  <p class="counts">
    <span><b>{connection.open_tasks}</b> {t('notion.open', { n: connection.open_tasks })}</span>
    {#if connection.overdue_tasks > 0}
      <span class="late"><b>{connection.overdue_tasks}</b> {t('notion.overdue', { n: connection.overdue_tasks })}</span>
    {/if}
    <span><b>{connection.done_tasks}</b> {t('notion.doneCount', { n: connection.done_tasks })}</span>
  </p>

  <dl>
    <dt>{t('notion.dueDate')}</dt>
    <dd>{property(connection.due_property, t('notion.noDate'))}</dd>
    <dt>{t('notion.done')}</dt>
    <dd>{property(connection.done_property, t('notion.noDone'))}</dd>
    <dt>{t('notion.lastSync')}</dt>
    <dd>
      {#if connection.syncing}
        {t('notion.syncing')}
      {:else if connection.last_sync}
        {timeAgo(connection.last_sync, now)}
      {:else}
        {t('notion.never')}
      {/if}
    </dd>
  </dl>

  {#if connection.last_error}<p class="error">{connection.last_error}</p>{/if}
</article>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    background: #fff;
    box-shadow: inset 0 0 0 2px var(--paper-2);
    font-size: 13px;
  }
  .card.failed {
    box-shadow: inset 0 0 0 2px #ffb3aa;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .icon {
    flex-shrink: 0;
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    background: var(--paper);
  }
  .emoji {
    font-size: 15px;
    line-height: 1;
  }
  img {
    object-fit: cover;
  }
  .title {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    font-size: 14px;
    font-weight: 600;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .arrow {
    flex-shrink: 0;
    color: var(--muted);
  }
  .title:hover .name {
    text-decoration: underline;
  }
  .title:hover .arrow {
    color: var(--ink);
  }
  .remove {
    flex-shrink: 0;
    padding: 1px 6px;
    border: 0;
    background: none;
    font: inherit;
    font-size: 12px;
    color: var(--muted);
    cursor: pointer;
  }
  .remove:hover,
  .remove.confirming {
    background: #ffe1dd;
    color: #a3221a;
  }
  .counts {
    display: flex;
    gap: 10px;
    margin: 0;
    padding-left: 30px;
    color: var(--muted);
  }
  .counts b {
    font-weight: 600;
    color: var(--ink);
  }
  .counts .late,
  .counts .late b {
    color: #8f1d14;
  }
  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 2px 10px;
    margin: 0;
    padding-left: 30px;
    font-size: 12px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .error {
    margin: 0;
    padding: 5px 8px;
    background: #ffe1dd;
    color: #a3221a;
    font-size: 12px;
  }
</style>
