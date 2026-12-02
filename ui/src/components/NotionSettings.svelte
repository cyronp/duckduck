<script lang="ts">
  // Connects a Notion database (pulled in; changes made in the app are written
  // back), or shows the connection's state with "Sync now" and "Disconnect".
  import { onMount } from 'svelte';
  import * as api from '../lib/api';
  import { timeAgo } from '../lib/time';
  import NotionIcon from './NotionIcon.svelte';

  let { now, onBack }: { now: number; onBack: () => void } = $props();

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

<header>
  <h2><NotionIcon size={16} /> Notion</h2>
  <button class="btn quiet back" onclick={onBack}>Back</button>
</header>

{#if status?.connected}
  <div class="body">
    <p>
      Pulling tasks from <strong>{status.database_title}</strong> every 5 minutes. Checking one off
      or editing it here saves the change to Notion too.
    </p>
    <dl>
      <dt>Due date</dt>
      <dd>{status.due_property ?? (status.last_sync ? 'no date property' : '…')}</dd>
      <dt>Done</dt>
      <dd>{status.done_property ?? (status.last_sync ? 'no checkbox or status' : '…')}</dd>
      <dt>Last sync</dt>
      <dd>
        {#if status.syncing}Syncing…{:else if status.last_sync}{timeAgo(status.last_sync, now)}{:else}never{/if}
      </dd>
    </dl>
    {#if status.last_error}<p class="error">{status.last_error}</p>{/if}
    {#if error}<p class="error">{error}</p>{/if}
    <div class="actions">
      <button class="btn quiet" disabled={busy} onclick={() => act(api.disconnectNotion)}>Disconnect</button>
      <button class="btn" disabled={busy || status.syncing} onclick={() => act(api.syncNotion)}>
        Sync now
      </button>
    </div>
  </div>
{:else if status}
  <form class="body" onsubmit={connect}>
    <ol>
      <li>Create an integration at <strong>notion.so/profile/integrations</strong> and copy its secret.</li>
      <li>In your tasks database: <strong>•••</strong> → <strong>Connections</strong> → add it.</li>
      <li>Paste the secret and the database's link below.</li>
    </ol>
    <label>
      Integration secret
      <input type="password" bind:value={token} placeholder="ntn_…" autocomplete="off" />
    </label>
    <label>
      Database link
      <input bind:value={database} placeholder="https://www.notion.so/…" autocomplete="off" />
    </label>
    {#if error}<p class="error">{error}</p>{/if}
    <div class="actions">
      <button type="submit" class="btn" disabled={busy || !token.trim() || !database.trim()}>
        {busy ? 'Connecting…' : 'Connect'}
      </button>
    </div>
  </form>
{/if}

<style>
  header {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-bottom: 2px solid var(--paper-2);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
  }
  .back {
    font-size: 13px;
    padding: 2px 10px;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
    font-size: 13px;
    overflow-y: auto;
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
