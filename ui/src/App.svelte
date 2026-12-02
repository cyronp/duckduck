<script lang="ts">
  // The duck widget window: the duck and its chatbox. The task panel is a
  // separate window (TaskPanel.svelte) that opens above the chatbox, so this
  // window never resizes.
  import { onMount } from 'svelte';
  import Mascot from './components/Mascot.svelte';
  import SpeechBubble from './components/SpeechBubble.svelte';
  import * as api from './lib/api';
  import { createWanderer, type Pose, type Wanderer } from './lib/wander';

  let mascot = $state<api.MascotState | null>(null);
  /** Whether the task panel window is open. */
  let expanded = $state(false);
  let bubbleEl: HTMLDivElement;
  let hovered = $state(false);
  let leaveTimer: ReturnType<typeof setTimeout> | undefined;
  let speaking = $state(false);
  let pose = $state<Pose>({ action: 'idle', facing: 'left', frame: 0 });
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
      const state = await api.getMascotState();
      if (state.speech !== mascot?.speech) speak();
      mascot = state;
    } catch (e) {
      console.error(e);
    }
  }

  function speak() {
    speaking = true;
    clearTimeout(speakTimer);
    speakTimer = setTimeout(() => (speaking = false), 1600);
  }

  async function run(action: () => Promise<unknown>) {
    try {
      await action();
    } catch (e) {
      console.error(e);
    }
  }

  // `panel-changed` sets `expanded`, also when the panel closes itself (Esc).
  function toggleTasks() {
    if (expanded) run(api.closePanel);
    else run(() => api.openPanel(bubbleEl.getBoundingClientRect().top));
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && expanded) run(api.closePanel);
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
    const unlistenPanel = api.onPanelChanged((open) => (expanded = open));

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
      .catch(console.error);

    return () => {
      wanderer?.stop();
      unlisten.then((off) => off());
      unlistenPanel.then((off) => off());
    };
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="app">
  <div bind:this={bubbleEl} role="presentation" onmouseenter={() => hover(true)} onmouseleave={() => hover(false)}>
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
  .duck-spot {
    flex-shrink: 0;
    display: flex;
    justify-content: center;
    margin-top: -4px;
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
