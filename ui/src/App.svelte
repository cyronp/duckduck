<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Mascot from './components/Mascot.svelte';
  import SpeechBubble from './components/SpeechBubble.svelte';
  import AddTask from './components/AddTask.svelte';
  import TaskList from './components/TaskList.svelte';
  import * as api from './lib/api';
  import { createWanderer, type Pose, type Wanderer } from './lib/wander';

  let tasks = $state<api.Task[]>([]);
  let mascot = $state<api.MascotState | null>(null);
  let expanded = $state(false);
  /** What the open task panel shows: the list, or the new-task form. */
  let view = $state<'list' | 'add'>('list');
  let hovered = $state(false);
  let leaveTimer: ReturnType<typeof setTimeout> | undefined;
  let speaking = $state(false);
  let pose = $state<Pose>({ action: 'idle', facing: 'left', frame: 0 });
  let now = $state(Date.now());
  let error = $state<string | null>(null);
  let speakTimer: ReturnType<typeof setTimeout> | undefined;
  let wanderer: Wanderer | undefined;
  /** How far left of the bottom-right corner the duck may wander, in logical px. */
  const ROAM = 240;

  const mood = $derived(mascot?.mood ?? 'happy');
  const pending = $derived(mascot?.stats.pending ?? 0);
  const overdue = $derived(mascot?.stats.overdue ?? 0);
  // The duck's head is left of centre when facing left, right of it otherwise.
  const tailOffset = $derived(pose.facing === 'left' ? -5 : 5);

  async function refresh() {
    try {
      const [list, state] = await Promise.all([api.listTasks(), api.getMascotState()]);
      if (state.speech !== mascot?.speech) speak();
      tasks = list;
      mascot = state;
      now = Date.now();
      error = null;
    } catch (e) {
      error = String(e);
    }
  }

  function speak() {
    speaking = true;
    clearTimeout(speakTimer);
    speakTimer = setTimeout(() => (speaking = false), 1600);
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

  // Grow the window before showing the panel, and hide the panel before
  // shrinking, so the content never renders into a too-small window.
  async function toggleTasks() {
    if (expanded) {
      expanded = false;
      view = 'list';
      await tick();
      await run(() => api.setExpanded(false));
    } else {
      await run(() => api.setExpanded(true));
      expanded = true;
    }
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape' || !expanded) return;
    // Esc steps back from the form to the list, then closes the panel.
    if (view === 'add') view = 'list';
    else toggleTasks();
  }

  // The duck stands still while you're pointing at it or using the task panel.
  // Hovering the duck or its chatbox sits it down. Leaving waits a moment so
  // crossing the gap between the two doesn't make it hop up for one step.
  function hover(on: boolean) {
    clearTimeout(leaveTimer);
    if (on) hovered = true;
    else leaveTimer = setTimeout(() => (hovered = false), 300);
  }

  // Read the flags before the optional call: `wanderer?.setPaused(...)` skips
  // its argument while `wanderer` is undefined, and the effect would then never
  // subscribe to them.
  $effect(() => {
    const paused = expanded || hovered;
    wanderer?.setPaused(paused);
  });

  onMount(() => {
    refresh();
    const unlisten = api.onTasksChanged(refresh);
    const clock = setInterval(() => (now = Date.now()), 30_000);

    api
      .getStage()
      .then((stage) => {
        const right = Math.max(0, stage.width - stage.widget_width);
        wanderer = createWanderer({
          move: api.moveWidget,
          onPose: (p) => (pose = p),
          mood: () => mood,
          range: { min: Math.max(0, right - ROAM), max: right },
          x: stage.x,
        });
        wanderer.setPaused(expanded || hovered);
        wanderer.start();
      })
      .catch((e) => (error = String(e)));

    return () => {
      wanderer?.stop();
      unlisten.then((off) => off());
      clearInterval(clock);
    };
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="app">
  {#if expanded}
    <div class="panel-area">
      <section class="panel pixel-box pop">
        {#if view === 'add'}
          <AddTask onAdd={addTask} onCancel={() => (view = 'list')} />
        {:else}
          <header>
            <h2>Tasks</h2>
            <button class="btn add-btn" onclick={() => (view = 'add')}>+ Add task</button>
          </header>
          <TaskList
            {tasks}
            {now}
            onToggle={(id) => run(() => api.toggleTask(id))}
            onDelete={(id) => run(() => api.deleteTask(id))}
          />
        {/if}
        {#if error}<p class="error">{error}</p>{/if}
      </section>
    </div>
  {/if}

  <div role="presentation" onmouseenter={() => hover(true)} onmouseleave={() => hover(false)}>
    <SpeechBubble text={mascot?.speech ?? '…'} {mood} {tailOffset} onClose={() => run(api.closeWidget)}>
      <button class="tasks-btn" class:open={expanded} onclick={toggleTasks} aria-expanded={expanded}>
        {expanded ? 'Hide' : 'Tasks'}
        <span class="count">{pending}</span>
        {#if overdue > 0}<span class="count late" title="{overdue} overdue">{overdue}!</span>{/if}
      </button>
    </SpeechBubble>
  </div>

  <div class="duck-spot">
    <div role="presentation" onmouseenter={() => hover(true)} onmouseleave={() => hover(false)}>
      <Mascot {mood} {speaking} action={pose.action} facing={pose.facing} frame={pose.frame} onPoke={() => wanderer?.poke()} />
    </div>
  </div>
</div>

<style>
  /* Anchored to the taskbar: everything stacks up from the duck's feet. */
  .app {
    height: 100vh;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    gap: 8px;
    padding: 6px 6px 0;
  }
  /* Fills the space above the chatbox; the card sits at its bottom. */
  .panel-area {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    /* Room for the card's outline and drop shadow. */
    padding: 3px 3px 14px;
  }
  /* One card: a header and a plain list that scrolls when it's long. */
  .panel {
    flex: 0 1 auto;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .panel header {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-bottom: 2px solid var(--paper-2);
  }
  .panel h2 {
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
  }
  .add-btn {
    font-size: 13px;
    padding: 2px 10px;
  }
  .duck-spot {
    flex-shrink: 0;
    display: flex;
    justify-content: center;
    margin-top: -4px;
  }
  .error {
    flex-shrink: 0;
    margin: 0;
    padding: 6px 10px;
    background: #ffe1dd;
    color: #a3221a;
    font-size: 13px;
  }

  .tasks-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    white-space: nowrap;
    padding: 2px 6px 2px 8px;
    border: 0;
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    color: var(--ink);
    background: var(--accent);
    cursor: pointer;
    box-shadow:
      inset -2px -2px 0 0 #e0a800,
      0 0 0 2px var(--ink);
  }
  .tasks-btn:active,
  .tasks-btn.open {
    box-shadow:
      inset 2px 2px 0 0 #e0a800,
      0 0 0 2px var(--ink);
  }
  .count {
    padding: 0 4px;
    background: var(--paper);
    text-transform: none;
  }
  .count.late {
    background: #ff4f5e;
    color: #fff;
  }
</style>
