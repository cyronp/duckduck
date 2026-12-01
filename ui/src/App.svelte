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

<div class="app">
  <section class="hero">
    <Mascot mood={mascot?.mood ?? 'happy'} {speaking} />
    <SpeechBubble text={mascot?.speech ?? '…'} mood={mascot?.mood ?? 'happy'} stats={mascot?.stats} />
  </section>

  <AddTask onAdd={(title, dueAt) => run(() => api.addTask(title, dueAt))} />
  {#if error}<p class="error pixel-box pop">{error}</p>{/if}
  <TaskList
    {tasks}
    {now}
    onToggle={(id) => run(() => api.toggleTask(id))}
    onDelete={(id) => run(() => api.deleteTask(id))}
  />
</div>

<style>
  .app {
    height: 100vh;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 6px 10px 0;
  }
  .hero {
    display: flex;
    align-items: flex-end;
    gap: 4px;
    min-height: 150px;
  }
  .error {
    margin: 0 3px;
    padding: 6px 10px;
    --paper: #ffe1dd;
    color: #a3221a;
    font-size: 13px;
  }
</style>
