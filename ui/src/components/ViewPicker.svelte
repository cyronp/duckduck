<script lang="ts">
  // The task list's views on the settings page: a card for each, with a tiny
  // pixel drawing of how the panel looks in it and a line on what it does.
  import type { TaskView } from '../lib/api';
  import { t, type Key } from '../lib/i18n.svelte';

  let {
    value,
    disabled = false,
    labelledBy,
    onChange,
  }: {
    value: TaskView;
    disabled?: boolean;
    /** The id of the heading that names the choice. */
    labelledBy: string;
    onChange: (view: TaskView) => void;
  } = $props();

  const VIEWS: { view: TaskView; name: Key; hint: Key }[] = [
    { view: 'grouped', name: 'view.grouped', hint: 'view.groupedHint' },
    { view: 'filters', name: 'view.filters', hint: 'view.filtersHint' },
    { view: 'agenda', name: 'view.agenda', hint: 'view.agendaHint' },
  ];
</script>

<div class="views" role="radiogroup" aria-labelledby={labelledBy}>
  {#each VIEWS as option (option.view)}
    <label class="view" class:on={value === option.view}>
      <input
        type="radio"
        name="task-view"
        value={option.view}
        checked={value === option.view}
        {disabled}
        onchange={() => onChange(option.view)}
      />
      <span class="pv" aria-hidden="true">
        {#if option.view === 'grouped'}
          <span class="head"><span class="l" style="width: 26%"></span><span class="btn-px"></span></span>
          <span class="g"><span class="l red" style="width: 30%"></span></span>
          <span class="r tight"><span class="b"></span><span class="l" style="width: 62%"></span><span class="c red"></span></span>
          <span class="g"><span class="l orange" style="width: 22%"></span></span>
          <span class="r tight"><span class="b"></span><span class="l" style="width: 50%"></span><span class="c orange"></span></span>
          <span class="r tight"><span class="b"></span><span class="l" style="width: 70%"></span><span class="c plain"></span></span>
          <span class="g"><span class="l" style="width: 36%"></span></span>
          <span class="g folded"><span class="l" style="width: 18%"></span></span>
        {:else if option.view === 'filters'}
          <span class="head"><span class="search"></span><span class="btn-px"></span></span>
          <span class="tabs"><span class="tab on"></span><span class="tab"></span><span class="tab"></span><span class="tab"></span></span>
          {#each [70, 52] as w, i (i)}
            <span class="two">
              <span class="r"><span class="b"></span><span class="l" style="width: {w}%"></span></span>
              <span class="r sub"><span class="c {i === 0 ? 'red' : 'orange'}"></span><span class="l faint" style="width: 34%"></span><span class="c status"></span></span>
            </span>
          {/each}
        {:else}
          <span class="day"><span class="l" style="width: 24%"></span></span>
          <span class="a"><span class="tm red"></span><span class="dot red"></span><span class="l" style="width: 52%"></span></span>
          <span class="nowline"><span class="tm red"></span><span class="line"></span></span>
          <span class="a"><span class="tm"></span><span class="dot orange"></span><span class="l" style="width: 64%"></span></span>
          <span class="a"><span class="tm"></span><span class="dot"></span><span class="l" style="width: 44%"></span></span>
          <span class="day"><span class="l" style="width: 30%"></span></span>
          <span class="a"><span class="tm"></span><span class="dot"></span><span class="l" style="width: 58%"></span></span>
        {/if}
      </span>
      <span class="name">{t(option.name)}</span>
      <span class="hint">{t(option.hint)}</span>
    </label>
  {/each}
</div>

<style>
  .views {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .view {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 6px;
    background: var(--paper);
    box-shadow: inset 0 0 0 2px var(--paper-2);
    cursor: pointer;
  }
  .view:hover {
    box-shadow: inset 0 0 0 2px var(--muted);
  }
  .view.on {
    background: #fff3d6;
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  .view:has(input:focus-visible) {
    outline: 2px solid var(--ink);
    outline-offset: 2px;
  }
  .view:has(input:disabled) {
    cursor: progress;
  }
  /* The radio itself is hidden: the card is what's picked. */
  input {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: 0;
    opacity: 0;
    pointer-events: none;
  }
  .name {
    margin-top: 3px;
    font-size: 13px;
    font-weight: 600;
  }
  .on .name::before {
    content: '▸ ';
  }
  .hint {
    font-size: 11px;
    /* Room for the longest hint, so the three cards line up. */
    min-height: 4lh;
    line-height: 1.25;
    color: var(--muted);
  }

  /* The drawing: a little card made of bars, one "pixel" being 1 px. */
  .pv {
    display: flex;
    flex-direction: column;
    gap: 3px;
    height: 66px;
    padding: 5px;
    overflow: hidden;
    background: #fff;
    box-shadow: inset 0 0 0 2px var(--paper-2);
  }
  .pv > span {
    flex-shrink: 0;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
    height: 7px;
    margin-bottom: 1px;
  }
  .btn-px {
    width: 14px;
    height: 6px;
    background: var(--accent);
    box-shadow: 0 0 0 1px var(--ink);
  }
  .r {
    display: flex;
    align-items: center;
    gap: 3px;
    height: 6px;
  }
  .r.tight {
    height: 5px;
  }
  .b {
    flex-shrink: 0;
    width: 5px;
    height: 5px;
    box-shadow: inset 0 0 0 1px var(--ink);
  }
  .l {
    height: 3px;
    background: #cbbba3;
  }
  .l.red {
    background: #c0392b;
  }
  .l.orange {
    background: #d07a00;
  }
  .l.faint {
    background: #e4d8c3;
  }
  .c {
    flex-shrink: 0;
    width: 12px;
    height: 5px;
    margin-left: auto;
    background: var(--paper-2);
  }
  .c.red {
    background: #ffb3aa;
  }
  .c.orange {
    background: #ffd9a1;
  }
  .c.status {
    width: 10px;
    background: #d3e5ef;
  }
  .r.sub {
    padding-left: 8px;
  }
  .r.sub .c:first-child {
    margin-left: 0;
  }
  .g {
    display: flex;
    align-items: center;
    height: 6px;
    padding: 0 3px;
    background: var(--paper-2);
  }
  .g .l {
    height: 2px;
    background: var(--ink);
  }
  .g.folded {
    opacity: 0.6;
  }
  .search {
    flex: 1;
    height: 7px;
    box-shadow: inset 0 0 0 1px var(--paper-2);
    background: #fff;
  }
  .tabs {
    display: flex;
    gap: 2px;
    height: 6px;
  }
  .tab {
    flex: 1;
    background: var(--paper-2);
  }
  .tab.on {
    background: var(--accent);
    box-shadow: inset 0 0 0 1px var(--ink);
  }
  .two {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding-top: 2px;
  }
  .day {
    display: flex;
    align-items: center;
    height: 5px;
  }
  .day .l {
    height: 2px;
    background: var(--ink);
  }
  .a,
  .nowline {
    display: flex;
    align-items: center;
    gap: 3px;
    height: 5px;
  }
  .tm {
    flex-shrink: 0;
    width: 8px;
    height: 2px;
    background: #cbbba3;
  }
  .tm.red {
    background: #c0392b;
  }
  .dot {
    flex-shrink: 0;
    width: 5px;
    height: 5px;
    box-shadow: inset 0 0 0 1px var(--ink);
  }
  .dot.red {
    background: #ffb3aa;
    box-shadow: inset 0 0 0 1px #8f1d14;
  }
  .dot.orange {
    background: #ffd9a1;
    box-shadow: inset 0 0 0 1px #8a4b00;
  }
  .nowline .line {
    flex: 1;
    height: 1px;
    background: #d8392b;
  }
</style>
