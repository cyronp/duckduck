<script lang="ts">
  import { onMount } from 'svelte';
  import Mascot from './components/Mascot.svelte';
  import SpeechBubble from './components/SpeechBubble.svelte';
  import AddTask from './components/AddTask.svelte';
  import TaskList from './components/TaskList.svelte';
  import * as api from './lib/api';

  let tasks = $state<api.Task[]>([]);
  let mascot = $state<api.MascotState | null>(null);
  let speaking = $state(false);
  let now = $state(Date.now());
  let error = $state<string | null>(null);
  let speakTimer: ReturnType<typeof setTimeout> | undefined;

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
  async function run(action: () => Promise<unknown>) {
    try {
      await action();
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => {
    refresh();
    const unlisten = api.onTasksChanged(refresh);
    const clock = setInterval(() => (now = Date.now()), 30_000);
    return () => {
      unlisten.then((off) => off());
      clearInterval(clock);
    };
  });
</script>

<div class="app" data-mood={mascot?.mood ?? 'happy'}>
  <section class="hero">
    <Mascot mood={mascot?.mood ?? 'happy'} {speaking} />
    <SpeechBubble text={mascot?.speech ?? '…'} />
  </section>

  <section class="tasks">
    <AddTask onAdd={(title, dueAt) => run(() => api.addTask(title, dueAt))} />
    {#if error}<p class="error">{error}</p>{/if}
    <TaskList
      {tasks}
      {now}
      onToggle={(id) => run(() => api.toggleTask(id))}
      onDelete={(id) => run(() => api.deleteTask(id))}
    />
  </section>
</div>

<style>
  .app {
    --tint: #fff4d6;
    height: 100vh;
    display: flex;
    flex-direction: column;
  }
  .app[data-mood='proud'] { --tint: #e3f7e8; }
  .app[data-mood='alert'] { --tint: #ffefd9; }
  .app[data-mood='worried'] { --tint: #fde6e4; }
  .app[data-mood='desperate'] { --tint: #fbd9da; }
  .app[data-mood='sleeping'] { --tint: #e9e9fb; }

  .hero {
    height: 45%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 12px 16px 10px;
    background: var(--tint);
    transition: background 0.5s;
  }
  .tasks {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding: 12px 12px 0;
  }
  .error {
    margin: 6px 4px 0;
    color: #c0392b;
    font-size: 12px;
  }
</style>
