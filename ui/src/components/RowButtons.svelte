<script lang="ts">
  // The end of a task row: the Notion icon, which opens a synced task's page,
  // and the chevron, which opens the task's full view.
  import type { Task } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import NotionIcon from './NotionIcon.svelte';

  let {
    task,
    onOpen,
    onDetail,
  }: {
    task: Task;
    /** Opens a synced task where it came from. */
    onOpen: (id: string) => void;
    /** Shows the task's full view. */
    onDetail: (id: string) => void;
  } = $props();
</script>

{#if task.source === 'notion'}
  <button
    class="icon source"
    onclick={() => onOpen(task.id)}
    title={t('detail.openNotion')}
    aria-label={t('list.openNotion', { title: task.title })}
  >
    <NotionIcon />
  </button>
{/if}
<button
  class="icon detail"
  onclick={() => onDetail(task.id)}
  title={t('list.details')}
  aria-label={t('list.detailsOf', { title: task.title })}
>
  <!-- A pixel chevron. -->
  <svg width="8" height="14" viewBox="0 0 4 7" shape-rendering="crispEdges" aria-hidden="true">
    <path d="M0 0h1v1H0zM1 1h1v1H1zM2 2h1v1H2zM3 3h1v1H3zM2 4h1v1H2zM1 5h1v1H1zM0 6h1v1H0z" fill="currentColor" />
  </svg>
</button>

<style>
  .icon {
    flex-shrink: 0;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }
  .source:hover,
  .source:focus-visible {
    outline: 2px solid var(--ink);
    outline-offset: -1px;
  }
  .detail:hover,
  .detail:focus-visible {
    background: var(--ink);
    color: var(--paper);
    outline: none;
  }
</style>
