<script lang="ts">
  // One Notion property's value, for reading.
  import type { Field } from '../lib/api';
  import { chipStyle, isEmpty } from '../lib/fields';
  import { formatDate } from '../lib/time';
  import { t } from '../lib/i18n.svelte';

  let { field }: { field: Field } = $props();
</script>

{#if isEmpty(field)}
  <span class="none">—</span>
{:else if (field.type === 'select' || field.type === 'status') && field.option}
  <span class="chip" style={chipStyle(field.option.color)}>{field.option.name}</span>
{:else if field.type === 'multi_select'}
  <span class="chips">
    {#each field.options as option (option.id)}
      <span class="chip" style={chipStyle(option.color)}>{option.name}</span>
    {/each}
  </span>
{:else if field.type === 'date' && field.date}
  {formatDate(field.date.start)}{#if field.date.end}&nbsp;→ {formatDate(field.date.end)}{/if}
{:else if field.type === 'checkbox'}
  {field.checked ? t('common.yes') : t('common.no')}
{:else if field.type === 'number'}
  {field.number}
{:else if 'text' in field}
  <span class="text">{field.text}</span>
{/if}

<style>
  .none {
    color: var(--muted);
  }
  .chips {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .text {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>
