<script lang="ts">
  // Connects one more Notion database: the setup steps, the integration
  // secret (or the one of a database already connected, which usually works
  // for the whole workspace) and the database's link.
  import * as api from '../lib/api';
  import { t } from '../lib/i18n.svelte';

  let {
    connections,
    onConnected,
    onCancel,
  }: {
    /** The databases already connected, whose secrets can be reused. */
    connections: api.NotionConnection[];
    onConnected: (status: api.NotionStatus) => void;
    /** Shows a Cancel button. */
    onCancel?: () => void;
  } = $props();

  /** A connected database's id to reuse the secret of, '' for a new secret; null until picked. */
  let picked = $state<string | null>(null);
  const reuse = $derived(picked ?? connections[0]?.id ?? '');
  let token = $state('');
  let database = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);

  const ready = $derived(database.trim() !== '' && (reuse !== '' || token.trim() !== ''));

  async function connect(event: SubmitEvent) {
    event.preventDefault();
    if (!ready || busy) return;
    busy = true;
    error = null;
    try {
      const status = await api.connectNotion(reuse ? '' : token, database, reuse || null);
      token = database = '';
      onConnected(status);
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<form onsubmit={connect}>
  <ol>
    <li>
      <span class="num">1</span>
      <span>{t('notion.step1a')} <strong>notion.so/profile/integrations</strong> {t('notion.step1b')}</span>
    </li>
    <li>
      <span class="num">2</span>
      <span>{t('notion.step2a')} <kbd>•••</kbd> › <kbd>{t('notion.connections')}</kbd> › {t('notion.step2b')}</span>
    </li>
    <li><span class="num">3</span><span>{t('notion.step3')}</span></li>
  </ol>

  {#if connections.length > 0}
    <label>
      {t('notion.secret')}
      <select value={reuse} onchange={(e) => (picked = e.currentTarget.value)}>
        {#each connections as c (c.id)}
          <option value={c.id}>{t('notion.secretFrom', { title: c.title })}</option>
        {/each}
        <option value="">{t('notion.newSecret')}</option>
      </select>
    </label>
  {/if}
  {#if !reuse}
    <label>
      {connections.length > 0 ? t('notion.newSecretLabel') : t('notion.secret')}
      <input type="password" bind:value={token} placeholder="ntn_…" autocomplete="off" />
    </label>
  {/if}
  <label>
    {t('notion.link')}
    <input bind:value={database} placeholder="https://www.notion.so/…" autocomplete="off" />
  </label>

  {#if error}<p class="error">{error}</p>{/if}

  <div class="actions">
    {#if onCancel}
      <button type="button" class="btn quiet" onclick={onCancel}>{t('common.cancel')}</button>
    {/if}
    <button type="submit" class="btn" disabled={busy || !ready}>
      {busy ? t('notion.connecting') : t('notion.connect')}
    </button>
  </div>
</form>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: 10px;
    font-size: 13px;
  }
  ol {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
    line-height: 1.3;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .num {
    flex-shrink: 0;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    font-size: 12px;
    font-weight: 600;
    background: var(--accent);
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  kbd {
    font: inherit;
    padding: 0 4px;
    background: var(--paper-2);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-weight: 600;
  }
  input,
  select {
    width: 100%;
    min-width: 0;
    font: inherit;
    font-weight: 400;
    font-size: 14px;
    padding: 5px 8px;
    border: 0;
    border-radius: 0;
    background: #fff;
    color: inherit;
    outline: none;
    box-shadow: inset 0 0 0 2px var(--paper-2);
  }
  select {
    cursor: pointer;
  }
  input:focus,
  select:focus {
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  input::placeholder {
    color: var(--muted);
  }
  .error {
    margin: 0;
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
