<script lang="ts">
  // Edits a Notion task's properties. Only the changed ones are saved, in one
  // update of the page; properties Notion computes aren't listed.
  import { onMount, untrack } from 'svelte';
  import * as api from '../lib/api';
  import { fromDraft, sortFields, toDraft } from '../lib/fields';
  import FieldInput from './FieldInput.svelte';
  import NotionIcon from './NotionIcon.svelte';
  import { t } from '../lib/i18n.svelte';

  let {
    task,
    onSave,
    onCancel,
  }: {
    task: api.Task;
    /** Resolves true once Notion took the edits; the form stays open on failure. */
    onSave: (edits: api.Field[]) => Promise<boolean>;
    onCancel: () => void;
  } = $props();

  // The form starts from the task as it was when opened; a sync meanwhile
  // doesn't overwrite what's being typed.
  const fields = sortFields((untrack(() => task).properties ?? []).filter((f) => f.editable));
  const initial = fields.map(toDraft);
  let drafts = $state(fields.map(toDraft));
  let options = $state<Record<string, api.Choice[]>>({});
  let busy = $state(false);
  let error = $state<string | null>(null);

  onMount(() => {
    api
      .notionOptions(task.id)
      .then((o) => (options = o))
      .catch((e) => (error = String(e)));
  });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    error = null;
    const edits: api.Field[] = [];
    try {
      fields.forEach((field, i) => {
        if (JSON.stringify(drafts[i]) === JSON.stringify(initial[i])) return;
        edits.push(fromDraft(field, drafts[i], options[field.name] ?? []));
      });
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      return;
    }
    if (edits.length === 0) return onCancel();
    busy = true;
    if (!(await onSave(edits))) busy = false;
  }
</script>

<header>
  <h2><NotionIcon size={16} /> {t('form.edit')}</h2>
</header>

<form class="form" onsubmit={submit}>
  <div class="fields">
    {#each fields as field, i (field.name)}
      <div class="field">
        <label for="field-{i}">{field.name}</label>
        <FieldInput {field} bind:draft={drafts[i]} options={options[field.name]} id="field-{i}" />
      </div>
    {:else}
      <p class="hint">{t('form.nothingEditable')}</p>
    {/each}
  </div>
  {#if error}<p class="error">{error}</p>{/if}
  <div class="actions">
    <span class="hint">{t('form.savedToNotion')}</span>
    <button type="button" class="btn quiet" onclick={onCancel}>{t('common.cancel')}</button>
    <button type="submit" class="btn" disabled={busy}>{busy ? t('common.saving') : t('common.save')}</button>
  </div>
</form>

<style>
  header {
    flex-shrink: 0;
    padding: 8px 10px;
    border-bottom: 2px solid var(--paper-2);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
  }
  form {
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .fields {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 13px;
  }
  .error {
    flex-shrink: 0;
    margin: 0 10px;
    padding: 6px 8px;
    background: #ffe1dd;
    color: #a3221a;
    font-size: 13px;
  }
  .actions {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 10px;
    padding: 8px 12px 12px;
  }
  .actions .hint {
    margin-right: auto;
  }
  .hint {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
</style>
