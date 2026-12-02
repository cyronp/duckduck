<script lang="ts">
  // The settings page's Notion section: connects a Notion database (pulled
  // in; changes made in the app are written back), or shows the connection's
  // state with "Sync now" and "Disconnect".
  import { onMount } from 'svelte';
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { timeAgo } from '../lib/time';

  let { now }: { now: number } = $props();

  let status = $state<api.NotionStatus | null>(null);
  let token = $state('');
  let database = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function act(action: () => Promise<api.NotionStatus>) {
    busy = true;
    error = null;
    try {
      status = await action();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  function connect(event: SubmitEvent) {
    event.preventDefault();
    if (!token.trim() || !database.trim() || busy) return;
    act(() => api.connectNotion(token, database)).then(() => {
      if (status?.connected) token = database = '';
    });
  }

  onMount(() => {
    api.notionStatus().then((s) => (status = s));
    const unlisten = api.onNotionChanged((s) => (status = s));
    return () => {
      unlisten.then((off) => off());
    };
  });
</script>

{#if status?.connected}
  <div class="notion">
    <p>
      {t('notion.pullingFrom')} <strong>{status.database_title}</strong>
      {t('notion.every')}
    </p>
    <dl>
      <dt>{t('notion.dueDate')}</dt>
      <dd>{status.due_property ?? (status.last_sync ? t('notion.noDate') : '…')}</dd>
      <dt>{t('notion.done')}</dt>
      <dd>{status.done_property ?? (status.last_sync ? t('notion.noDone') : '…')}</dd>
      <dt>{t('notion.lastSync')}</dt>
      <dd>
        {#if status.syncing}{t('notion.syncing')}{:else if status.last_sync}{timeAgo(status.last_sync, now)}{:else}{t(
            'notion.never',
          )}{/if}
      </dd>
    </dl>
    {#if status.last_error}<p class="error">{status.last_error}</p>{/if}
    {#if error}<p class="error">{error}</p>{/if}
    <div class="actions">
      <button class="btn quiet" disabled={busy} onclick={() => act(api.disconnectNotion)}>
        {t('notion.disconnect')}
      </button>
      <button class="btn" disabled={busy || status.syncing} onclick={() => act(api.syncNotion)}>
        {t('notion.syncNow')}
      </button>
    </div>
  </div>
{:else if status}
  <form class="notion" onsubmit={connect}>
    <ol>
      <li>{t('notion.step1a')} <strong>notion.so/profile/integrations</strong> {t('notion.step1b')}</li>
      <li>
        {t('notion.step2a')} <strong>•••</strong> → <strong>{t('notion.connections')}</strong> → {t('notion.step2b')}
      </li>
      <li>{t('notion.step3')}</li>
    </ol>
    <label>
      {t('notion.secret')}
      <input type="password" bind:value={token} placeholder="ntn_…" autocomplete="off" />
    </label>
    <label>
      {t('notion.link')}
      <input bind:value={database} placeholder="https://www.notion.so/…" autocomplete="off" />
    </label>
    {#if error}<p class="error">{error}</p>{/if}
    <div class="actions">
      <button type="submit" class="btn" disabled={busy || !token.trim() || !database.trim()}>
        {busy ? t('notion.connecting') : t('notion.connect')}
      </button>
    </div>
  </form>
{/if}

<style>
  .notion {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  p,
  ol {
    margin: 0;
  }
  ol {
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 12px;
    margin: 0;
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
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  input {
    min-width: 0;
    font: inherit;
    font-size: 14px;
    padding: 5px 8px;
    border: 0;
    border-radius: 0;
    background: #fff;
    color: inherit;
    outline: none;
    box-shadow: inset 0 0 0 2px var(--paper-2);
  }
  input:focus {
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  input::placeholder {
    color: var(--muted);
  }
  .error {
    padding: 6px 8px;
    background: #ffe1dd;
    color: #a3221a;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding: 2px 2px 4px;
  }
</style>
