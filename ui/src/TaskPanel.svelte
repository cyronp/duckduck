<script lang="ts">
  // The task panel window: built hidden with the duck and shown just above it,
  // in place of its chatbox (Rust places it). Shows the list, or the new-task form.
  import { onMount } from 'svelte';
  import AddTask from './components/AddTask.svelte';
  import NotionIcon from './components/NotionIcon.svelte';
  import NotionSettings from './components/NotionSettings.svelte';
  import TaskList from './components/TaskList.svelte';
  import * as api from './lib/api';

  let tasks = $state<api.Task[]>([]);
  let view = $state<'list' | 'add' | 'notion'>('list');
  let now = $state(Date.now());
  let error = $state<string | null>(null);

  async function refresh() {
    try {
      tasks = await api.listTasks();
      now = Date.now();
      error = null;
    } catch (e) {
      error = String(e);
    }
  }

  // Mutations emit `tasks-changed`, which triggers `refresh`.
  async function run(action: () => Promise<unknown>): Promise<boolean> {
    try {
      await action();
      return true;
    } catch (e) {
      error = String(e);
      return false;
    }
  }

  async function addTask(title: string, dueAt: string | null) {
    const ok = await run(() => api.addTask(title, dueAt));
    if (ok) view = 'list';
    return ok;
  }

  // Esc steps back from the form to the list, then closes the panel.
  function onKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape') return;
    if (view !== 'list') view = 'list';
    else run(api.closePanel);
  }

  onMount(() => {
    refresh();
    const unlisten = api.onTasksChanged(refresh);
    // The window is hidden, not closed, so start fresh on the list each time.
    const unlistenPanel = api.onPanelChanged((open) => {
      if (open) now = Date.now();
      else view = 'list';
    });
    const clock = setInterval(() => (now = Date.now()), 30_000);
    return () => {
      unlisten.then((off) => off());
      unlistenPanel.then((off) => off());
      clearInterval(clock);
    };
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="panel-area">
  <section class="panel pixel-box">
    {#if view === 'add'}
      <AddTask onAdd={addTask} onCancel={() => (view = 'list')} />
    {:else if view === 'notion'}
      <NotionSettings {now} onBack={() => (view = 'list')} />
    {:else}
      <header>
        <h2>Tasks</h2>
        <div class="header-actions">
          <button
            class="btn quiet icon-btn"
            onclick={() => (view = 'notion')}
            title="Notion sync"
            aria-label="Notion sync"
          >
            <NotionIcon size={16} />
          </button>
          <button class="btn add-btn" onclick={() => (view = 'add')}>+ Add task</button>
          <button class="close" onclick={() => run(api.closePanel)} title="Close tasks" aria-label="Close tasks">x</button>
        </div>
      </header>
      <TaskList
        {tasks}
        {now}
        onToggle={(id) => run(() => api.toggleTask(id))}
        onDelete={(id) => run(() => api.deleteTask(id))}
        onOpen={(id) => run(() => api.openTaskSource(id))}
      />
    {/if}
    {#if error}<p class="error">{error}</p>{/if}
  </section>
</div>

<style>
  /* The card stands on the bottom of the window, right above the duck. */
  .panel-area {
    height: 100vh;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    /* Room for the card's outline and drop shadow. */
    padding: 9px 9px 14px;
  }
  /* One card: a header and a plain list that scrolls when it's long. */
  .panel {
    flex: 0 1 auto;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  header {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-bottom: 2px solid var(--paper-2);
  }
  h2 {
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
  }
  .header-actions {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  /* Same look as the chatbox's close button. */
  .close {
    width: 18px;
    height: 18px;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    font-weight: 600;
    font-size: 13px;
    line-height: 1;
    color: var(--muted);
    cursor: pointer;
  }
  .close:hover {
    background: var(--ink);
    color: var(--paper);
  }
  .add-btn {
    font-size: 13px;
    padding: 2px 10px;
  }
  .icon-btn {
    display: grid;
    place-items: center;
    padding: 2px 6px;
  }
  .error {
    flex-shrink: 0;
    margin: 0;
    padding: 6px 10px;
    background: #ffe1dd;
    color: #a3221a;
    font-size: 13px;
  }
</style>
