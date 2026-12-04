<script lang="ts">
  // The duck widget window: the duck and its chatbox. The task panel is a
  // separate window (TaskPanel.svelte) that takes the chatbox's place above the
  // duck while it's open, so this window never resizes.
  //
  // Left alone for the nap delay set in the settings, the duck ducks under the
  // taskbar and its window hides (see window.rs). A reminder or the tray icon
  // brings it back up.
  import { onMount } from 'svelte';
  import Mascot from './components/Mascot.svelte';
  import SpeechBubble from './components/SpeechBubble.svelte';
  import * as api from './lib/api';
  import { t } from './lib/i18n.svelte';
  import { createDrag } from './lib/drag';
  import { createWanderer, type Pose, type Wanderer } from './lib/wander';

  let mascot = $state<api.MascotState | null>(null);
  /** Whether the task panel window is open. */
  let expanded = $state(false);
  let duckEl: HTMLDivElement;
  let hovered = $state(false);
  let leaveTimer: ReturnType<typeof setTimeout> | undefined;
  let speaking = $state(false);
  let pose = $state<Pose>({ action: 'idle', facing: 'left', frame: 0 });
  let speakTimer: ReturnType<typeof setTimeout> | undefined;
  let wanderer: Wanderer | undefined;
  /** How far the duck may wander from its spot, in logical px. */
  const ROAM = 240;
  /** The furthest right the widget's left edge can go; known once the stage is. */
  let right = 0;
  /** Where the widget is, kept up to date by every move. */
  let position: api.Placed = { x: 0, lift: 0 };

  let settings = $state<api.Settings | null>(null);
  /** Napping: under the taskbar, with the window hidden. */
  let away = $state(false);
  /**
   * On its way to a nap: `notice` while it says where it's going (only the
   * first time; pointing at it then cancels the nap), `going` while it ducks
   * under the taskbar.
   */
  let leaving = $state<'notice' | 'going' | null>(null);
  /** When the duck was last pointed at, clicked, dragged or busy with the panel. */
  let lastActive = Date.now();
  /** How long the first-nap notice shows before it goes. */
  const NOTICE_MS = 6000;
  /** The duck-under-the-taskbar transition, in the styles below. */
  const DUCK_UNDER_MS = 600;

  async function move(x: number) {
    position = { ...position, x: await api.moveWidget(x) };
    return position.x;
  }

  async function place(x: number, lift: number) {
    position = await api.dragWidget(x, lift);
    return position;
  }

  /** The stretch of taskbar the duck walks: ROAM px around `x`, kept on screen. */
  function rangeAround(x: number) {
    const min = Math.min(Math.max(0, x - ROAM / 2), Math.max(0, right - ROAM));
    return { min, max: Math.min(right, min + ROAM) };
  }

  // Dragging the duck: it panics while held, then flutters back down to the
  // taskbar and makes wherever it landed its new spot to wander around.
  const drag = createDrag({
    position: () => position,
    place,
    onGrab() {
      wanderer?.grab();
      if (expanded) run(api.closePanel);
    },
    onDrop(at) {
      wanderer?.setRange(rangeAround(at.x));
      wanderer?.drop(at);
    },
  });

  const mood = $derived(mascot?.mood ?? 'happy');
  const pinned = $derived(mascot?.pinned ?? false);
  /** Being used, or announcing a reminder: it doesn't nap. */
  const engaged = $derived(
    expanded || hovered || pinned || pose.action === 'scared' || pose.action === 'fall',
  );
  const pending = $derived(mascot?.stats.pending ?? 0);
  const overdue = $derived(mascot?.stats.overdue ?? 0);
  // The duck's head is left of centre when facing left, right of it otherwise.
  const tailOffset = $derived(pose.facing === 'left' ? -5 : 5);

  async function refresh() {
    try {
      const state = await api.getMascotState();
      if (state.speech !== mascot?.speech) speak();
      // A new reminder: a hop and a quack to catch your eye.
      if (state.pinned && !mascot?.pinned) wanderer?.poke();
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

  // `panel-changed` sets `expanded`, also when the panel closes itself (Esc or
  // its close button). The panel stands right above the duck, where the
  // chatbox was: the chatbox is hidden while the panel is open.
  function openTasks() {
    run(() => api.openPanel(duckEl.getBoundingClientRect().top));
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && expanded) run(api.closePanel);
  }

  // The duck stands still while you're pointing at it or using the task panel.
  // Hovering the duck or its chatbox sits it down. Leaving waits a moment so
  // crossing the gap between the two doesn't make it hop up for one step.
  function hover(on: boolean) {
    clearTimeout(leaveTimer);
    if (on) {
      hovered = true;
      // Pointing at a reminder is seeing it.
      if (pinned) run(api.seeReminder);
    } else leaveTimer = setTimeout(() => (hovered = false), 300);
  }

  const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

  // The nap delay counts from the end of the last interaction. Using the duck
  // while it says goodbye keeps it out.
  $effect(() => {
    if (engaged && leaving === 'notice') leaving = null;
    lastActive = Date.now();
  });

  function checkIdle() {
    const minutes = settings?.idle_minutes ?? 0;
    if (!minutes || away || leaving || engaged || position.lift > 0) return;
    if (Date.now() - lastActive >= minutes * 60_000) nap();
  }

  async function nap() {
    if (!settings?.nap_explained) {
      leaving = 'notice';
      speak();
      await wait(NOTICE_MS);
      if (leaving !== 'notice') return;
    }
    leaving = 'going';
    await wait(DUCK_UNDER_MS);
    const gone = await api.goAway().catch((e) => {
      console.error(e);
      return false;
    });
    // Refused (the panel just opened): it pops back up.
    away = gone;
    leaving = null;
    lastActive = Date.now();
  }

  function returned() {
    away = false;
    leaving = null;
    lastActive = Date.now();
    refresh();
    // Up from under the taskbar, then a hop and a quack.
    setTimeout(() => wanderer?.poke(), DUCK_UNDER_MS);
  }

  // Read the flags before the optional call: `wanderer?.setPaused(...)` skips
  // its argument while `wanderer` is undefined, and the effect would then never
  // subscribe to them.
  $effect(() => {
    const paused = expanded || hovered || away || leaving !== null;
    wanderer?.setPaused(paused);
  });

  onMount(() => {
    refresh();
    const unlisten = api.onTasksChanged(refresh);
    const unlistenReturn = api.onDuckReturned(returned);
    api.getSettings().then((s) => (settings = s), console.error);
    const unlistenSettings = api.onSettingsChanged((s) => (settings = s));
    const idleTimer = setInterval(checkIdle, 5000);
    const unlistenPanel = api.onPanelChanged((open) => {
      expanded = open;
      // The chatbox goes away under the cursor without a mouseleave, so don't
      // let it keep the duck sitting after the panel closes.
      if (open) {
        clearTimeout(leaveTimer);
        hovered = false;
      }
    });

    api
      .getStage()
      .then((stage) => {
        right = Math.max(0, stage.width - stage.widget_width);
        position = { x: stage.x, lift: stage.lift };
        wanderer = createWanderer({
          move,
          place,
          onPose: (p) => (pose = p),
          mood: () => mood,
          // It starts out in the bottom-right corner.
          range: { min: Math.max(0, right - ROAM), max: right },
          x: stage.x,
        });
        wanderer.setPaused(expanded || hovered || away || leaving !== null);
        // Reloaded mid-air (the window keeps its spot): fall back down.
        if (stage.lift > 0) wanderer.drop(position);
        wanderer.start();
      })
      .catch(console.error);

    return () => {
      wanderer?.stop();
      clearInterval(idleTimer);
      unlisten.then((off) => off());
      unlistenPanel.then((off) => off());
      unlistenReturn.then((off) => off());
      unlistenSettings.then((off) => off());
    };
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="app" class:under={away || leaving === 'going'}>
  {#if !expanded}
    <div class="chat" role="presentation" onmouseenter={() => hover(true)} onmouseleave={() => hover(false)}>
      <SpeechBubble
        text={leaving === 'notice' ? t('duck.napNotice') : (mascot?.speech ?? '…')}
        {mood}
        {tailOffset}
        onClose={() => run(api.closeWidget)}
      >
        <button class="tasks-btn" onclick={openTasks}>
          {t('duck.tasks')}
          <span class="count">{pending}</span>
          {#if overdue > 0}<span class="count late" title={t('duck.overdue', { n: overdue })}>{overdue}!</span>{/if}
        </button>
      </SpeechBubble>
    </div>
  {/if}

  <div class="duck-spot">
    <div
      bind:this={duckEl}
      class="grab"
      class:held={pose.action === 'scared'}
      role="presentation"
      onmouseenter={() => hover(true)}
      onmouseleave={() => hover(false)}
      onpointerdown={drag.pointerdown}
      onpointermove={drag.pointermove}
      onpointerup={drag.pointerup}
      onpointercancel={drag.pointerup}
    >
      <Mascot
        {mood}
        {speaking}
        action={pose.action}
        facing={pose.facing}
        frame={pose.frame}
        onPoke={() => {
          if (!drag.wasDrag()) wanderer?.poke();
        }}
      />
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
    transition: transform 0.6s steps(8);
  }
  .chat {
    transition:
      opacity 0.3s steps(3),
      transform 0.3s steps(3);
  }
  /* Napping: the duck sinks below the window's bottom edge, which is the top
     of the taskbar, so it looks like it ducks under it. The chatbox drops and
     fades first. */
  .under .duck-spot {
    transform: translateY(calc(100% + 8px));
  }
  .under .chat {
    opacity: 0;
    transform: translateY(12px);
  }
  @media (prefers-reduced-motion: reduce) {
    .duck-spot,
    .chat {
      transition: none;
    }
  }
  /* The pointer drags the duck, not the page. */
  .grab {
    touch-action: none;
  }
  .grab.held,
  .grab.held :global(.poke) {
    cursor: grabbing;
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
  .tasks-btn:active {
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
