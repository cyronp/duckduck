<script lang="ts">
  // The agenda view: open tasks on a timeline by day, with a red "now" line
  // in today. It opens scrolled to today; overdue days sit above, and a
  // "↑ n late" button leads back to them. Tasks without a date come under
  // Someday, and done ones under a folded Done.
  import { tick } from 'svelte';
  import type { Task } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { relativeDue } from '../lib/time';
  import { agendaDays, bucketOf, byDue, clockTime, sourceStatus, timeOfDay } from '../lib/views';
  import RowButtons from './RowButtons.svelte';
  import TaskCheck from './TaskCheck.svelte';

  let {
    tasks,
    now,
    revealKey,
    onToggle,
    onOpen,
    onDetail,
  }: {
    tasks: Task[];
    now: number;
    /** Changes each time the panel opens, to scroll back to today. */
    revealKey: number;
    /** Resolves false if the task couldn't be changed. */
    onToggle: (id: string) => Promise<boolean>;
    /** Opens a synced task where it came from. */
    onOpen: (id: string) => void;
    /** Shows the task's full view. */
    onDetail: (id: string) => void;
  } = $props();

  const days = $derived(agendaDays(tasks, now));
  const someday = $derived(tasks.filter((task) => !task.completed_at && !task.due_at));
  const done = $derived(tasks.filter((task) => task.completed_at).sort(byDue));
  const late = $derived(tasks.filter((task) => bucketOf(task, now) === 'overdue').length);
  const nowLabel = $derived(timeOfDay(now));

  let box = $state<HTMLDivElement>();
  let today = $state<HTMLElement>();
  let doneOpen = $state(false);
  /** Whether the list is scrolled down from its top, where overdue days are. */
  let scrolled = $state(false);

  $effect(() => {
    void revealKey;
    if (!box || !today) return;
    const [list, day] = [box, today];
    tick().then(() => {
      list.scrollTop = day.offsetTop;
      scrolled = list.scrollTop > 0;
    });
  });

  const isPast = (task: Task) => Date.parse(task.due_at!) < now;
</script>

{#snippet row(task: Task, time: string)}
  {@const isDone = task.completed_at !== null}
  {@const due = !isDone && task.due_at ? relativeDue(task.due_at, now) : null}
  {@const status = sourceStatus(task)}
  <li class="task" class:done={isDone}>
    <span class="time" class:late={due?.tone === 'overdue'}>{time}</span>
    <span class="rail"><TaskCheck {task} {onToggle} tone={due?.tone ?? null} /></span>
    <span class="body">
      <span class="title" title={task.title}>{task.title}</span>
      {#if (due && due.tone !== 'later') || status}
        <span class="meta">
          {#if due && due.tone !== 'later'}<span class={due.tone}>{due.text}</span>{/if}
          {#if due && due.tone !== 'later' && status}·{/if}
          {#if status}<span>{status.name}</span>{/if}
        </span>
      {/if}
    </span>
    <RowButtons {task} {onOpen} {onDetail} />
  </li>
{/snippet}

{#if tasks.length === 0}
  <p class="empty">{t('list.empty')}</p>
{:else}
  <div class="agenda" bind:this={box} onscroll={() => (scrolled = (box?.scrollTop ?? 0) > 0)}>
    {#if late > 0 && scrolled}
      <div class="late-anchor">
        <button class="late-btn" onclick={() => box?.scrollTo({ top: 0, behavior: 'smooth' })}>
          {t('agenda.late', { n: late })}
        </button>
      </div>
    {/if}

    {#each days as day (day.offset)}
      {#if day.offset === 0}
        <section bind:this={today}>
          <h3>{day.label} <span class="sub">{day.sub}</span></h3>
          <ul>
            {#each day.tasks.filter(isPast) as task (task.id)}
              {@render row(task, clockTime(task.due_at!) || t('agenda.allDay'))}
            {/each}
            <li class="now">
              <span class="time">{nowLabel}</span>
              <span class="now-dot"></span>
              <span class="now-line"></span>
              <span class="now-label">{t('agenda.now')}</span>
            </li>
            {#each day.tasks.filter((task) => !isPast(task)) as task (task.id)}
              {@render row(task, clockTime(task.due_at!) || t('agenda.allDay'))}
            {/each}
          </ul>
        </section>
      {:else}
        <section>
          <h3>{day.label} <span class="sub">{day.sub}</span></h3>
          <ul>
            {#each day.tasks as task (task.id)}
              {@render row(task, clockTime(task.due_at!) || t('agenda.allDay'))}
            {/each}
          </ul>
        </section>
      {/if}
    {/each}

    {#if someday.length > 0}
      <section>
        <h3>{t('agenda.someday')} <span class="sub">{someday.length}</span></h3>
        <ul>
          {#each someday as task (task.id)}
            {@render row(task, '')}
          {/each}
        </ul>
      </section>
    {/if}

    {#if done.length > 0}
      <section>
        <h3>
          <button class="fold" aria-expanded={doneOpen} onclick={() => (doneOpen = !doneOpen)}>
            <svg class="caret" class:folded={!doneOpen} width="10" height="10" viewBox="0 0 5 5" shape-rendering="crispEdges" aria-hidden="true">
              <path d="M0 1h5v1H0zM1 2h3v1H1zM2 3h1v1H2z" fill="currentColor" />
            </svg>
            {t('group.done')} <span class="sub">{done.length}</span>
          </button>
        </h3>
        {#if doneOpen}
          <ul>
            {#each done as task (task.id)}
              {@render row(task, '')}
            {/each}
          </ul>
        {/if}
      </section>
    {/if}
  </div>
{/if}

<style>
  .agenda {
    /* Natural height, shrinking (and scrolling) only when the list is long. */
    position: relative;
    flex: 0 1 auto;
    min-height: 0;
    overflow-y: auto;
    padding-bottom: 4px;
  }
  h3 {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: baseline;
    gap: 6px;
    margin: 0;
    padding: 5px 10px 3px;
    background: var(--paper);
    border-bottom: 2px solid var(--paper-2);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .sub {
    font-weight: 400;
    letter-spacing: 0;
    text-transform: none;
    color: var(--muted);
  }
  .fold {
    display: flex;
    align-items: baseline;
    gap: 6px;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    color: inherit;
    cursor: pointer;
  }
  .caret.folded {
    transform: rotate(-90deg);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .task {
    display: flex;
    align-items: center;
    min-height: 32px;
    padding-right: 8px;
  }
  .task:hover {
    background: #fff3d6;
  }
  /* Times ("14:40") fit on one line. A longer label like "o dia todo" wraps
     onto two instead of being cut, and the column keeps its width so the
     timeline stays straight. */
  .time {
    flex-shrink: 0;
    width: 48px;
    padding-left: 10px;
    font-size: 11px;
    line-height: 1.15;
    color: var(--muted);
    overflow: hidden;
  }
  .time.late {
    color: #8f1d14;
  }
  /* The timeline: a dotted line through every row, the checkbox on it. */
  .rail {
    position: relative;
    align-self: stretch;
    flex-shrink: 0;
    width: 18px;
    display: grid;
    place-items: center;
  }
  .rail::before {
    content: '';
    position: absolute;
    top: 0;
    bottom: 0;
    left: 8px;
    width: 2px;
    background: repeating-linear-gradient(#d9c9ad 0 2px, transparent 2px 4px);
  }
  .rail :global(input) {
    position: relative;
  }
  .body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    padding: 4px 6px 4px 8px;
  }
  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 14px;
  }
  .done .title {
    color: var(--muted);
    text-decoration: line-through;
  }
  .meta {
    display: flex;
    gap: 4px;
    font-size: 11px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
  }
  .meta .overdue {
    color: #8f1d14;
  }
  .meta .soon {
    color: #8a4b00;
  }
  .now {
    display: flex;
    align-items: center;
    height: 16px;
    padding-right: 10px;
  }
  .now .time {
    font-weight: 600;
    color: #8f1d14;
  }
  .now-dot {
    flex-shrink: 0;
    width: 8px;
    height: 8px;
    margin: 0 5px;
    background: #d8392b;
  }
  .now-line {
    flex: 1;
    height: 2px;
    background: #d8392b;
  }
  .now-label {
    padding-left: 6px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    color: #8f1d14;
  }
  /* Floats over the list's top edge without taking room in it. */
  .late-anchor {
    position: sticky;
    top: 0;
    z-index: 2;
    height: 0;
  }
  .late-btn {
    position: absolute;
    top: 3px;
    right: 10px;
    padding: 1px 6px;
    border: 0;
    background: #ffb3aa;
    color: #8f1d14;
    font: inherit;
    font-size: 12px;
    box-shadow: 0 0 0 2px #8f1d14;
    cursor: pointer;
  }
  .late-btn:hover {
    background: #ff9c90;
  }
  .empty {
    margin: 0;
    padding: 16px 10px;
    text-align: center;
    color: var(--muted);
  }
</style>
