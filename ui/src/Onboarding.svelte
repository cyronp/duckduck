<script lang="ts">
  // The first-run window (Rust opens it in place of the duck): what the app
  // is, how the task list should look, and Notion (connect databases, or
  // skip). The last step hands over to the duck.
  import { onMount } from 'svelte';
  import BigDuck from './components/BigDuck.svelte';
  import NotionConnectForm from './components/NotionConnectForm.svelte';
  import NotionDatabaseCard from './components/NotionDatabaseCard.svelte';
  import NotionIcon from './components/NotionIcon.svelte';
  import ViewPicker from './components/ViewPicker.svelte';
  import * as api from './lib/api';
  import { t } from './lib/i18n.svelte';

  const STEPS = 4;
  let step = $state(0);
  let view = $state<api.TaskView>('grouped');
  let viewBusy = $state(false);

  let notion = $state<api.NotionStatus | null>(null);
  const connections = $derived(notion?.connections ?? []);
  /** Whether the form for another database is open (with none yet, it always is). */
  let adding = $state(false);
  let removeError = $state<string | null>(null);
  let now = $state(Date.now());

  async function pickView(next: api.TaskView) {
    const before = view;
    view = next;
    viewBusy = true;
    try {
      view = (await api.setTaskView(next)).task_view;
    } catch (e) {
      view = before;
      console.error(e);
    } finally {
      viewBusy = false;
    }
  }

  async function remove(id: string) {
    removeError = null;
    try {
      notion = await api.disconnectNotion(id);
    } catch (e) {
      removeError = String(e);
    }
  }

  onMount(() => {
    api.getSettings().then((s) => (view = s.task_view), console.error);
    api.notionStatus().then((s) => (notion = s), console.error);
    const unlisten = api.onNotionChanged((s) => (notion = s));
    const clock = setInterval(() => (now = Date.now()), 30_000);
    return () => {
      unlisten.then((off) => off());
      clearInterval(clock);
    };
  });
</script>

<div class="window">
  <!-- The top strip drags the window, which has no title bar. -->
  <div class="top" data-tauri-drag-region>
    <div class="pips" aria-label={t('onboarding.step', { n: Math.min(step + 1, 3) })} data-tauri-drag-region>
      {#each Array(STEPS - 1) as _, i (i)}
        <span class="pip" class:on={i <= step}></span>
      {/each}
    </div>
  </div>

  {#if step === 0}
    <main class="center">
      <BigDuck label={t('onboarding.duck')} />
      <h1 class="name">Duck Duck</h1>
      <p class="lead">{t('onboarding.intro')}</p>
    </main>
    <footer class="single">
      <button class="btn big" onclick={() => (step = 1)}>{t('onboarding.start')}</button>
    </footer>
  {:else if step === 1}
    <main>
      <div class="ask">
        <BigDuck scale={3} label={t('onboarding.duck')} />
        <p class="bubble">{t('onboarding.viewAsk')}</p>
      </div>
      <div class="heading">
        <h1 id="onboarding-view">{t('onboarding.viewTitle')}</h1>
        <p class="hint">{t('onboarding.viewHint')}</p>
      </div>
      <ViewPicker value={view} disabled={viewBusy} labelledBy="onboarding-view" onChange={pickView} />
    </main>
    <footer>
      <button class="btn quiet big" onclick={() => (step = 0)}>{t('common.back')}</button>
      <button class="btn big" onclick={() => (step = 2)}>{t('onboarding.next')}</button>
    </footer>
  {:else if step === 2}
    <main>
      <div class="ask">
        <BigDuck scale={3} label={t('onboarding.duck')} />
        <NotionIcon size={40} />
      </div>
      <div class="heading">
        <h1>{t('onboarding.notionTitle')}</h1>
        <p class="hint">{t('onboarding.notionText')}</p>
      </div>
      {#if connections.length > 0}
        <div class="cards">
          {#each connections as connection (connection.id)}
            <NotionDatabaseCard {connection} {now} onRemove={remove} />
          {/each}
        </div>
        {#if removeError}<p class="error">{removeError}</p>{/if}
      {/if}
      {#if notion && (connections.length === 0 || adding)}
        <NotionConnectForm
          {connections}
          onConnected={(s) => {
            notion = s;
            adding = false;
          }}
          onCancel={connections.length > 0 ? () => (adding = false) : undefined}
        />
      {:else if connections.length > 0}
        <button class="btn quiet add" onclick={() => (adding = true)}>{t('notion.addAnother')}</button>
      {/if}
    </main>
    <footer>
      <button class="btn quiet big" onclick={() => (step = 1)}>{t('common.back')}</button>
      {#if connections.length > 0}
        <button class="btn big" onclick={() => (step = 3)}>{t('onboarding.next')}</button>
      {:else}
        <button class="btn quiet big" onclick={() => (step = 3)}>{t('onboarding.skip')}</button>
      {/if}
    </footer>
  {:else}
    <main class="center">
      <BigDuck celebrating label={t('onboarding.duck')} />
      <h1 class="done">{t('onboarding.doneTitle')}</h1>
      <p class="lead">{t('onboarding.doneText')}</p>
      <!-- Where to find it: the duck and its chatbox on the taskbar. -->
      <div class="taskbar" aria-hidden="true">
        <span class="chat"><b>{t('duck.tasks')}</b></span>
        <BigDuck scale={2} label="" />
      </div>
    </main>
    <footer>
      <button class="btn quiet big" onclick={() => (step = 2)}>{t('common.back')}</button>
      <button class="btn big" onclick={() => api.finishOnboarding().catch(console.error)}>{t('onboarding.go')}</button>
    </footer>
  {/if}
</div>

<style>
  .window {
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--paper);
    box-shadow: inset 0 0 0 3px var(--ink);
  }
  .top {
    flex-shrink: 0;
    display: flex;
    justify-content: center;
    padding: 18px 24px 0;
  }
  .pips {
    display: flex;
    gap: 6px;
  }
  .pip {
    width: 10px;
    height: 10px;
    background: var(--paper-2);
    box-shadow: inset 0 0 0 2px #d9c9ad;
  }
  .pip.on {
    background: var(--accent);
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  main {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 24px 28px 0;
    overflow-y: auto;
  }
  main.center {
    align-items: center;
    justify-content: center;
    gap: 14px;
    padding: 0 56px;
    text-align: center;
  }
  footer {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 16px 28px 32px;
  }
  footer.single {
    justify-content: center;
    padding-bottom: 40px;
  }
  .btn.big {
    font-size: 16px;
    padding: 6px 20px;
  }
  h1 {
    margin: 0;
    font-size: 26px;
    font-weight: 600;
  }
  .name {
    margin-top: 10px;
    font-size: 44px;
    line-height: 1;
    letter-spacing: 0.02em;
  }
  .done {
    margin-top: 10px;
    font-size: 36px;
    line-height: 1;
  }
  .lead {
    max-width: 360px;
    margin: 0;
    font-size: 16px;
    line-height: 1.4;
    color: #5a4a3e;
  }
  .heading {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .hint {
    margin: 0;
    font-size: 14px;
    line-height: 1.35;
    color: var(--muted);
  }
  .ask {
    display: flex;
    align-items: center;
    gap: 16px;
  }
  .bubble {
    position: relative;
    margin: 0 0 0 4px;
    padding: 6px 12px;
    background: var(--paper);
    font-size: 15px;
    font-weight: 600;
    box-shadow:
      0 -2px 0 0 var(--ink),
      0 2px 0 0 var(--ink),
      -2px 0 0 0 var(--ink),
      2px 0 0 0 var(--ink);
  }
  /* The bubble's pixel tail, pointing at the duck. */
  .bubble::before {
    content: '';
    position: absolute;
    left: -8px;
    top: 50%;
    width: 6px;
    height: 6px;
    margin-top: -3px;
    background: var(--ink);
  }
  .cards {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .add {
    align-self: flex-start;
  }
  .error {
    margin: 0;
    padding: 6px 8px;
    background: #ffe1dd;
    color: #a3221a;
    font-size: 13px;
  }
  .taskbar {
    display: flex;
    align-items: flex-end;
    gap: 8px;
    margin-top: 6px;
    padding: 10px 14px 0;
    background: #2f3a44;
    box-shadow: 0 0 0 2px var(--ink);
  }
  .chat {
    margin-bottom: 26px;
    padding: 4px 8px;
    background: var(--paper);
    font-size: 12px;
    box-shadow: 0 0 0 2px var(--ink);
  }
  .chat b {
    display: inline-block;
    padding: 0 6px;
    background: var(--accent);
    box-shadow: 0 0 0 1px var(--ink);
  }
</style>
