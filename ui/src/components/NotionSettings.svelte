<script lang="ts">
  // The settings page's Notion section: a card for each connected database
  // (open it, see what's synced, remove it), "Sync now" for all of them, and
  // a form to connect another. With none connected, the form shows at once.
  import { onMount } from 'svelte';
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import NotionConnectForm from './NotionConnectForm.svelte';
  import NotionDatabaseCard from './NotionDatabaseCard.svelte';

  let { now }: { now: number } = $props();

  let status = $state<api.NotionStatus | null>(null);
  let adding = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);

  const connections = $derived(status?.connections ?? []);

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

  onMount(() => {
    api.notionStatus().then((s) => (status = s));
    const unlisten = api.onNotionChanged((s) => (status = s));
    return () => {
      unlisten.then((off) => off());
    };
  });
</script>

{#if status}
  <div class="notion">
    {#if connections.length === 0}
      <NotionConnectForm {connections} onConnected={(s) => (status = s)} />
    {:else}
      <p>{t('notion.intro')}</p>
      <div class="cards">
        {#each connections as connection (connection.id)}
          <NotionDatabaseCard
            {connection}
            {now}
            disabled={busy}
            onRemove={(id) => act(() => api.disconnectNotion(id))}
          />
        {/each}
      </div>
      {#if error}<p class="error">{error}</p>{/if}
      {#if adding}
        <div class="add">
          <NotionConnectForm
            {connections}
            onConnected={(s) => {
              status = s;
              adding = false;
            }}
            onCancel={() => (adding = false)}
          />
        </div>
      {:else}
        <div class="actions">
          <button class="btn quiet" onclick={() => (adding = true)}>{t('notion.addAnother')}</button>
          <button class="btn" disabled={busy || status.syncing} onclick={() => act(api.syncNotion)}>
            {status.syncing ? t('notion.syncing') : t('notion.syncNow')}
          </button>
        </div>
      {/if}
    {/if}
  </div>
{/if}

<style>
  .notion {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  p {
    margin: 0;
  }
  .cards {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .add {
    padding-top: 10px;
    border-top: 2px dashed var(--paper-2);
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
