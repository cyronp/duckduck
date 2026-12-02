<script lang="ts">
  // The input for one editable Notion property. Edits `draft` (see lib/fields.ts).
  import type { Choice, Field } from '../lib/api';
  import { chipStyle, choicesFor, type Draft } from '../lib/fields';
  import { isDayOnly } from '../lib/time';
  import { t } from '../lib/i18n.svelte';

  let {
    field,
    draft = $bindable(),
    options = [],
    id,
  }: {
    field: Field;
    draft: Draft;
    /** The database's options for this property, if it has any. */
    options?: Choice[];
    /** For the label's `for`. */
    id: string;
  } = $props();

  const choices = $derived(choicesFor(field, options));

  /** Switches the date inputs between a day and a day with a time. */
  function setTime(on: boolean) {
    const convert = (value: string) => {
      if (!value) return value;
      if (on) return isDayOnly(value) ? `${value}T09:00` : value;
      return value.slice(0, 10);
    };
    draft.time = on;
    draft.start = convert(draft.start);
    draft.end = convert(draft.end);
  }

  function toggleOption(optionId: string) {
    draft.ids = draft.ids.includes(optionId)
      ? draft.ids.filter((x) => x !== optionId)
      : [...draft.ids, optionId];
  }

  function clearDate() {
    draft.start = '';
    draft.end = '';
    draft.range = false;
  }
</script>

{#if field.type === 'title'}
  <input {id} bind:value={draft.text} />
{:else if field.type === 'rich_text'}
  <textarea {id} bind:value={draft.text} rows="3"></textarea>
{:else if field.type === 'number'}
  <input {id} inputmode="decimal" bind:value={draft.text} />
{:else if field.type === 'url'}
  <input {id} type="url" bind:value={draft.text} placeholder="https://…" />
{:else if field.type === 'email'}
  <input {id} type="email" bind:value={draft.text} />
{:else if field.type === 'phone_number'}
  <input {id} type="tel" bind:value={draft.text} />
{:else if field.type === 'checkbox'}
  <input {id} type="checkbox" bind:checked={draft.checked} />
{:else if field.type === 'select' || field.type === 'status'}
  <select {id} bind:value={draft.id}>
    <!-- Notion always has a status; a select can be empty. -->
    {#if field.type === 'select'}<option value="">—</option>{/if}
    {#each choices as choice (choice.id)}
      <option value={choice.id}>{choice.name}</option>
    {/each}
  </select>
{:else if field.type === 'multi_select'}
  <div class="chips" {id} role="group">
    {#each choices as choice (choice.id)}
      {@const on = draft.ids.includes(choice.id)}
      <button
        type="button"
        class="chip option"
        class:on
        style={on ? chipStyle(choice.color) : undefined}
        aria-pressed={on}
        onclick={() => toggleOption(choice.id)}>{choice.name}</button
      >
    {:else}
      <span class="hint">{t('field.noOptions')}</span>
    {/each}
  </div>
{:else if field.type === 'date'}
  <div class="date">
    {#if draft.time}
      <input {id} type="datetime-local" bind:value={draft.start} />
      {#if draft.range}<input type="datetime-local" bind:value={draft.end} aria-label={t('field.end', { name: field.name })} />{/if}
    {:else}
      <input {id} type="date" bind:value={draft.start} />
      {#if draft.range}<input type="date" bind:value={draft.end} aria-label={t('field.end', { name: field.name })} />{/if}
    {/if}
    <div class="date-options">
      <label><input type="checkbox" checked={draft.time} onchange={(e) => setTime(e.currentTarget.checked)} /> {t('field.time')}</label>
      <label><input type="checkbox" bind:checked={draft.range} /> {t('field.endDate')}</label>
      {#if draft.start}<button type="button" class="link" onclick={clearDate}>{t('field.clear')}</button>{/if}
    </div>
  </div>
{/if}

<style>
  textarea {
    min-height: 60px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .option {
    border: 0;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    background: #fff;
    color: var(--muted);
    box-shadow: inset 0 0 0 2px var(--paper-2);
  }
  .option.on {
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  .date {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .date-options {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 12px;
  }
  .date-options label {
    display: flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
  }
  .link {
    margin-left: auto;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    color: var(--muted);
    text-decoration: underline;
    cursor: pointer;
  }
  .hint {
    font-size: 12px;
    color: var(--muted);
  }
</style>
