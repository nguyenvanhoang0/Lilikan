<!-- Danh sách chỗ sẽ thay chữ, nhóm theo Quyển và gập sẵn (phiếu P-F21; A20 mục 2, `.gxs`). Mỗi chỗ có ô chọn riêng và
     hiện đúng chữ sẽ viết, kể cả kiểu hoa thường. -->
<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import { recased } from "../../bridge/recased";
  import { t } from "../../i18n/translate";
  import {
    countPlaces,
    docName,
    formatCount,
    type PlaceGroup,
  } from "./rename-plan";

  interface Props {
    groups: readonly PlaceGroup[];
    // Tên mới đang gõ; trống thì chưa biết chữ sẽ viết.
    name: string;
    // ID các chỗ đã bỏ chọn.
    dropped: SvelteSet<string>;
    disabled?: boolean;
  }

  let { groups, name, dropped, disabled = false }: Props = $props();

  const id = $props.id();
  const opened = new SvelteSet<string>();

  function toggle(key: string): void {
    if (!opened.delete(key)) opened.add(key);
  }

  function choose(anchor: string, chosen: boolean): void {
    if (chosen) dropped.delete(anchor);
    else dropped.add(anchor);
  }
</script>

<ul class="groups">
  {#each groups as { key, label, docs }, index (key)}
    {@const open = opened.has(key)}
    <li class="group">
      <button
        type="button"
        class="head"
        aria-expanded={open}
        aria-controls={open ? `${id}-${index}` : undefined}
        onclick={() => toggle(key)}
      >
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
          <path
            d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3V4ZM5 17a3 3 0 0 1 3-3h11"
          />
        </svg>
        <span>{label}</span>
        <b>{formatCount(countPlaces(docs, dropped))}</b>
        <svg class="chevron" class:open viewBox="0 0 12 12" aria-hidden="true">
          <path d="M3 4.5 6 7.5 9 4.5" />
        </svg>
      </button>
      {#if open}
        <div class="docs" id={`${id}-${index}`}>
          {#each docs as { doc, places } (`${doc.context_id}/${doc.doc_id}`)}
            <section aria-label={docName(doc)}>
              <h3>{docName(doc)}</h3>
              <ul>
                {#each places as { anchor_id, text, before, after, casing } (anchor_id)}
                  <li class="place">
                    <label>
                      <input
                        type="checkbox"
                        checked={!dropped.has(anchor_id)}
                        {disabled}
                        onchange={({ currentTarget }) =>
                          choose(anchor_id, currentTarget.checked)}
                      />
                      <span>
                        {before}{#if dropped.has(anchor_id) || name === ""}<b>
                            {text}
                          </b>{:else}<del>{text}</del>
                          <ins>{recased(name, casing)}</ins>{/if}{after}
                      </span>
                    </label>
                  </li>
                {/each}
              </ul>
            </section>
          {/each}
        </div>
      {/if}
    </li>
  {/each}
</ul>
<p class="sr-only" role="status">
  {t("wiki_browse.rename.chosen", {
    count: formatCount(
      groups.reduce((sum, { docs }) => sum + countPlaces(docs, dropped), 0),
    ),
  })}
</p>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .groups {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-3) / 2);
  }

  .group {
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    inline-size: 100%;
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: 0;
    border-radius: inherit;
    background: transparent;
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    text-align: start;
    cursor: pointer;
  }

  .head:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .head span {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  b {
    font-weight: var(--font-weight-strong);
    font-variant-numeric: tabular-nums;
  }

  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .icon {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    color: var(--color-text-muted);
    stroke-width: 1.8;
  }

  .chevron {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    stroke-width: 1.5;
  }

  .chevron.open {
    transform: rotate(180deg);
  }

  .docs {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: 0 var(--space-3) var(--space-3);
  }

  h3 {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  /* Năm nghìn chỗ trong một Quyển: dòng ngoài tầm mắt không phải dựng hình. */
  .place {
    content-visibility: auto;
    contain-intrinsic-block-size: auto var(--control-height);
  }

  label {
    display: flex;
    gap: var(--space-2);
    padding: var(--space-1) 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    cursor: pointer;
  }

  label span {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  input {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    margin: 0;
    accent-color: var(--color-accent);
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  del {
    color: var(--color-text-muted);
  }

  ins {
    font-weight: var(--font-weight-strong);
    text-decoration: none;
  }

  .sr-only {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
