<script lang="ts">
  // The task panel window: built hidden with the duck and shown just above it,
  // in place of its chatbox (Rust places it). Shows the list (in the view
  // picked in the settings), a task's full view, the add and edit forms, or
  // the settings page.
  import { onMount } from 'svelte';
  import AgendaTaskList from './components/AgendaTaskList.svelte';
  import DotsIcon from './components/DotsIcon.svelte';
  import FilteredTaskList from './components/FilteredTaskList.svelte';
  import GroupedTaskList from './components/GroupedTaskList.svelte';
  import NotionTaskForm from './components/NotionTaskForm.svelte';
  import Settings from './components/Settings.svelte';
  import TaskDetail from './components/TaskDetail.svelte';
  import TaskForm from './components/TaskForm.svelte';
  import * as api from './lib/api';
  import { t } from './lib/i18n.svelte';

  let tasks = $state<api.Task[]>([]);
  let view = $state<'list' | 'add' | 'settings' | 'detail' | 'edit'>('list');
  /** The task the detail view and the edit form are about. */
  let openId = $state<string | null>(null);
  let now = $state(Date.now());
  let error = $state<string | null>(null);
  /** How the list is laid out; set on the settings page. */
  let taskView = $state<api.TaskView>('grouped');
  /** The search box's text, in the search & filters view. */
  let query = $state('');
  /** Goes up each time the panel opens, so the agenda scrolls back to today. */
  let revealKey = $state(0);

  const open = $derived(tasks.find((t) => t.id === openId) ?? null);

  // A task that goes away (deleted, or gone from Notion) closes its views.
  $effect(() => {
    if ((view === 'detail' || view === 'edit') && !open) view = 'list';
  });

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
      error = null;
      return true;
    } catch (e) {
      error = String(e);
      return false;
    }
  }

  /** Runs `action`, then shows `next` if it worked. */
  async function then(action: () => Promise<unknown>, next: typeof view) {
    const ok = await run(action);
    if (ok) view = next;
    return ok;
  }

  function show(next: typeof view, id: string | null = openId) {
    error = null;
    openId = id;
    view = next;
  }

  // Esc steps back: from the edit form to the task, from anything else to
  // the list, from a search to the whole list, and from the list closes the panel.
  function onKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape') return;
    if (view === 'edit') show('detail');
    else if (view !== 'list') show('list');
    else if (query) query = '';
    else run(api.closePanel);
  }

  onMount(() => {
    refresh();
    const unlisten = api.onTasksChanged(refresh);
    api.getSettings().then((s) => (taskView = s.task_view), console.error);
    const unlistenSettings = api.onSettingsChanged((s) => (taskView = s.task_view));
    // The window is hidden, not closed, so start fresh on the list each time.
    const unlistenPanel = api.onPanelChanged((isOpen) => {
      if (isOpen) {
        now = Date.now();
        revealKey++;
      } else {
        show('list', null);
        query = '';
      }
    });
    const clock = setInterval(() => (now = Date.now()), 30_000);
    return () => {
      unlisten.then((off) => off());
      unlistenPanel.then((off) => off());
      unlistenSettings.then((off) => off());
      clearInterval(clock);
    };
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="panel-area">
  <section class="panel pixel-box">
    {#if view === 'add'}
      <TaskForm onSubmit={(input) => then(() => api.addTask(input), 'list')} onCancel={() => show('list')} />
    {:else if view === 'settings'}
      <Settings {now} onBack={() => show('list')} />
    {:else if view === 'detail' && open}
      <TaskDetail
        task={open}
        {now}
        onBack={() => show('list')}
        onEdit={() => show('edit')}
        onToggle={(id) => run(() => api.toggleTask(id))}
        onDelete={(id) => then(() => api.deleteTask(id), 'list')}
        onOpen={(id) => run(() => api.openTaskSource(id))}
      />
    {:else if view === 'edit' && open}
      {#if api.isSynced(open)}
        <NotionTaskForm
          task={open}
          onSave={(edits) => then(() => api.editNotionTask(open.id, edits), 'detail')}
          onCancel={() => show('detail')}
        />
      {:else}
        <TaskForm
          task={open}
          onSubmit={(input) => then(() => api.updateTask(open.id, input), 'detail')}
          onCancel={() => show('detail')}
        />
      {/if}
    {:else}
      <header>
        {#if taskView === 'filters'}
          <label class="search">
            <svg width="12" height="12" viewBox="0 0 8 8" shape-rendering="crispEdges" aria-hidden="true">
              <path d="M2 0h3v1H2zM1 1h1v1H1zM5 1h1v1H5zM0 2h1v3H0zM6 2h1v3H6zM1 5h1v1H1zM5 5h1v1H5zM2 6h3v1H2zM6 6h1v1H6zM7 7h1v1H7z" fill="currentColor" />
            </svg>
            <input
              type="search"
              bind:value={query}
              placeholder={t('search.placeholder', { n: tasks.length })}
              aria-label={t('search.label')}
            />
          </label>
        {:else}
          <h2>{t('panel.tasks')}</h2>
        {/if}
        <div class="header-actions">
          <button
            class="btn quiet icon-btn"
            onclick={() => show('settings')}
            title={t('panel.settings')}
            aria-label={t('panel.settings')}
          >
            <DotsIcon />
          </button>
          <button class="btn add-btn" onclick={() => show('add')}>{t('panel.add')}</button>
          <button class="minimize" onclick={() => run(api.closePanel)} title={t('panel.close')} aria-label={t('panel.close')}>
            <!-- A pixel "_": the card tucks back into the chatbox. -->
            <svg width="10" height="10" viewBox="0 0 8 8" shape-rendering="crispEdges" aria-hidden="true">
              <path d="M0 6h8v2H0z" fill="currentColor" />
            </svg>
          </button>
        </div>
      </header>
      {@const onToggle = (id: string) => run(() => api.toggleTask(id))}
      {@const onOpen = (id: string) => run(() => api.openTaskSource(id))}
      {@const onDetail = (id: string) => show('detail', id)}
      {#if taskView === 'filters'}
        <FilteredTaskList {tasks} {now} {query} {onToggle} {onOpen} {onDetail} />
      {:else if taskView === 'agenda'}
        <AgendaTaskList {tasks} {now} {revealKey} {onToggle} {onOpen} {onDetail} />
      {:else}
        <GroupedTaskList {tasks} {now} {onToggle} {onOpen} {onDetail} />
      {/if}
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
  /* One card: a header and a body that scrolls when it's long. */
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
    gap: 10px;
    padding: 8px 10px;
    border-bottom: 2px solid var(--paper-2);
  }
  /* The search & filters view's search box, in place of the title. */
  .search {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 8px;
    background: #fff;
    color: var(--muted);
    box-shadow: inset 0 0 0 2px var(--paper-2);
  }
  .search:focus-within {
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  .search input {
    flex: 1;
    min-width: 0;
    padding: 0;
    border: 0;
    outline: none;
    background: none;
    font: inherit;
    font-size: 13px;
    color: var(--ink);
  }
  .search input::placeholder {
    color: var(--muted);
  }
  .search input::-webkit-search-cancel-button {
    display: none;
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
  /* Sized and colored like the chatbox's close button. */
  .minimize {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }
  .minimize:hover {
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
