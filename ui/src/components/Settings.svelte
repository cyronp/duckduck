<script lang="ts">
  // The settings page: opening at login, the language, when the duck naps and
  // reminds, the task list's view, and Notion sync.
  import { onMount } from 'svelte';
  import * as api from '../lib/api';
  import { LANGUAGES, t } from '../lib/i18n.svelte';
  import NotionIcon from './NotionIcon.svelte';
  import NotionSettings from './NotionSettings.svelte';
  import ViewPicker from './ViewPicker.svelte';

  let { now, onBack }: { now: number; onBack: () => void } = $props();

  let settings = $state<api.Settings | null>(null);
  let busy = $state(false);
  let error = $state<string | null>(null);

  /** "1 day", "2 h", "30 min". */
  function reminderLabel(minutes: number) {
    if (minutes === 1440) return t('settings.oneDay');
    if (minutes >= 60) return t('settings.hours', { n: minutes / 60 });
    return t('settings.minutes', { n: minutes });
  }

  function toggleReminder(minutes: number) {
    if (!settings) return;
    const on = settings.reminders.includes(minutes);
    const next = on ? settings.reminders.filter((m) => m !== minutes) : [...settings.reminders, minutes];
    save(() => api.setReminders(next.sort((a, b) => b - a)));
  }

  async function save(action: () => Promise<api.Settings>) {
    busy = true;
    error = null;
    try {
      settings = await action();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  onMount(() => {
    api.getSettings().then((s) => (settings = s), (e) => (error = String(e)));
    const unlisten = api.onSettingsChanged((s) => (settings = s));
    return () => {
      unlisten.then((off) => off());
    };
  });
</script>

<header>
  <h2>{t('settings.title')}</h2>
  <button class="btn quiet back" onclick={onBack}>{t('common.back')}</button>
</header>

<div class="body">
  <section>
    <h3>{t('settings.general')}</h3>
    {#if settings}
      <label class="row toggle">
        <span class="text">
          {t('settings.autostart')}
          <span class="hint">{t('settings.autostartHint')}</span>
        </span>
        <input
          type="checkbox"
          checked={settings.autostart}
          disabled={busy}
          onchange={(e) => {
            const input = e.currentTarget;
            const enabled = input.checked;
            save(() => api.setAutostart(enabled)).then(() => {
              // Put a failed click back.
              if (settings) input.checked = settings.autostart;
            });
          }}
        />
      </label>
      <label class="row">
        <span class="text">{t('settings.language')}</span>
        <select
          value={settings.language}
          disabled={busy}
          onchange={(e) => {
            const language = e.currentTarget.value;
            save(() => api.setLanguage(language));
          }}
        >
          {#each LANGUAGES as option (option.code)}
            <option value={option.code}>{option.name}</option>
          {/each}
        </select>
      </label>
    {/if}
    {#if error}<p class="error">{error}</p>{/if}
  </section>

  {#if settings}
    <section>
      <h3>{t('settings.duck')}</h3>
      <label class="row">
        <span class="text">
          {t('settings.nap')}
          <span class="hint">{t('settings.napHint')}</span>
        </span>
        <select
          value={settings.idle_minutes}
          disabled={busy}
          onchange={(e) => {
            const minutes = Number(e.currentTarget.value);
            save(() => api.setIdleMinutes(minutes));
          }}
        >
          {#each api.IDLE_CHOICES as minutes (minutes)}
            <option value={minutes}>{minutes ? t('settings.minutes', { n: minutes }) : t('settings.napNever')}</option>
          {/each}
        </select>
      </label>
      <div class="text">
        <span id="reminders-heading">{t('settings.reminders')}</span>
        <span class="hint">{t('settings.remindersHint')}</span>
      </div>
      <div class="offsets" role="group" aria-labelledby="reminders-heading">
        {#each api.REMINDER_CHOICES as minutes (minutes)}
          {@const on = settings.reminders.includes(minutes)}
          <button
            type="button"
            class="chip offset"
            class:on
            aria-pressed={on}
            disabled={busy}
            onclick={() => toggleReminder(minutes)}>{reminderLabel(minutes)}</button
          >
        {/each}
      </div>
    </section>

    <section>
      <h3 id="task-view-heading">{t('settings.view')}</h3>
      <ViewPicker
        value={settings.task_view}
        disabled={busy}
        labelledBy="task-view-heading"
        onChange={(view) => save(() => api.setTaskView(view))}
      />
    </section>
  {/if}

  <section>
    <h3><NotionIcon size={14} /> {t('settings.notion')}</h3>
    <NotionSettings {now} />
  </section>
</div>

<style>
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
  .back {
    font-size: 13px;
    padding: 2px 10px;
  }
  .body {
    min-height: 0;
    overflow-y: auto;
    font-size: 13px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
  }
  section + section {
    border-top: 2px dashed var(--paper-2);
  }
  h3 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    color: var(--muted);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .toggle {
    cursor: pointer;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .hint {
    font-size: 12px;
    color: var(--muted);
  }
  select {
    font: inherit;
    font-size: 13px;
    padding: 3px 6px;
    border: 0;
    border-radius: 0;
    background: #fff;
    color: inherit;
    outline: none;
    box-shadow: inset 0 0 0 2px var(--paper-2);
    cursor: pointer;
  }
  select:focus {
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  .offsets {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .offset {
    border: 0;
    font: inherit;
    font-size: 12px;
    padding: 2px 8px;
    cursor: pointer;
    background: #fff;
    color: var(--muted);
    box-shadow: inset 0 0 0 2px var(--paper-2);
  }
  .offset.on {
    background: var(--accent);
    color: var(--ink);
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  .error {
    margin: 0;
    padding: 6px 8px;
    background: #ffe1dd;
    color: #a3221a;
  }
</style>
