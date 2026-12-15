<!-- Trang catalog UI: tự gom ví dụ, đổi chủ đề, kiểu trình bày và thanh cuộn ngay trên trang. -->
<script lang="ts">
  import { lookup, t } from "../../i18n/translate";
  import { SETTING_KEY } from "../../types/gen/codes";
  import {
    applyAppearance,
    applyScrollbar,
    DEFAULT_LAYOUT_STYLE,
    DEFAULT_SCROLLBAR,
    DEFAULT_THEME,
    LAYOUT_STYLES,
    SCROLLBARS,
    THEMES,
    type LayoutStyle,
    type Theme,
  } from "../token/appearance";
  import { CATALOG_ENTRIES } from "./catalog-entries";
  import labels from "./catalog-labels.json";

  const sampleCells = Array.from({ length: 64 }, (_, index) => index + 1);

  let theme = $state<Theme>(DEFAULT_THEME);
  let layoutStyle = $state<LayoutStyle>(DEFAULT_LAYOUT_STYLE);

  function themeLabel(value: Theme): string {
    const key = `ui.theme.${value}`;
    return Object.hasOwn(labels, key) ? lookup(labels, key) : t(key);
  }

  $effect(() => {
    applyAppearance(theme, layoutStyle);
  });
</script>

<div class="catalog">
  <header class="toolbar">
    <h1>{t("catalog.page.title")}</h1>
    <div class="theme-choice">
      <label for="catalog-theme">{t("catalog.toolbar.theme")}</label>
      <select id="catalog-theme" bind:value={theme}>
        {#each THEMES as value (value)}
          <option {value}>{themeLabel(value)}</option>
        {/each}
      </select>
    </div>
    <fieldset>
      <legend>{t("catalog.toolbar.layout_style")}</legend>
      <div class="options">
        {#each LAYOUT_STYLES as value (value)}
          <label>
            <input
              type="radio"
              name="layout-style"
              {value}
              bind:group={layoutStyle}
            />
            <span>{t(`ui.layout_style.${value}`)}</span>
          </label>
        {/each}
      </div>
    </fieldset>
    <fieldset>
      <legend id="catalog-scrollbar-label">
        {lookup(labels, "catalog.toolbar.scrollbar")}
      </legend>
      <div class="options">
        {#each SCROLLBARS as value (value)}
          <label>
            <input
              type="radio"
              name={SETTING_KEY.local["ui.scrollbar"]}
              {value}
              checked={value === DEFAULT_SCROLLBAR}
              onchange={() => applyScrollbar(value)}
            />
            <span>{lookup(labels, `catalog.scrollbar.${value}`)}</span>
          </label>
        {/each}
      </div>
    </fieldset>
  </header>

  <main>
    <p class="count">
      {t("catalog.page.entry_count", { count: CATALOG_ENTRIES.length })}
    </p>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (Vùng cuộn cần nhận tiêu điểm để dùng phím.) -->
    <div
      class="scrollbar-sample"
      role="region"
      aria-labelledby="catalog-scrollbar-label"
      tabindex="0"
    >
      <div class="scrollbar-sample-grid" aria-hidden="true">
        {#each sampleCells as cell (cell)}
          <span>{cell}</span>
        {/each}
      </div>
    </div>
    {#each CATALOG_ENTRIES as entry (`${entry.area}/${entry.name}`)}
      <section
        class="entry"
        aria-labelledby={`catalog-${entry.area}-${entry.name}`}
        data-catalog-entry={entry.name}
      >
        <h2 id={`catalog-${entry.area}-${entry.name}`}>
          <code>{entry.name}</code>
          <span class="area">{entry.area}</span>
        </h2>
        <entry.component />
      </section>
    {:else}
      <p>{t("catalog.page.empty")}</p>
    {/each}
  </main>
</div>

<style>
  /* Chỉ áp khi trang catalog được dựng: bỏ lề mặc định để nền token phủ kín cửa sổ. */
  :global(body) {
    margin: 0;
  }

  .catalog {
    min-height: 100vh;
    background: var(--color-bg);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  .toolbar {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-4) var(--space-5);
    padding: var(--space-3) var(--space-5);
    background: var(--color-chrome);
    border-bottom: var(--border-width) solid var(--color-line);
    border-radius: 0 0 var(--radius-chrome) var(--radius-chrome);
    box-shadow: var(--shadow-chrome);
  }

  h1 {
    margin: 0 auto 0 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
    font-weight: var(--font-weight-strong);
  }

  fieldset,
  .theme-choice {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend,
  .theme-choice label {
    float: left;
    margin-right: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  select {
    min-block-size: var(--control-height);
    padding-inline: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
  }

  .options {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    padding: var(--space-1);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
  }

  label {
    position: relative;
    display: inline-flex;
  }

  input {
    position: absolute;
    opacity: 0;
    inset: 0;
    margin: 0;
  }

  label span {
    display: inline-flex;
    align-items: center;
    height: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--selected-ring-width) solid transparent;
    border-radius: var(--radius-control);
    font-size: var(--font-size-secondary);
    white-space: nowrap;
    cursor: pointer;
  }

  input:checked + span {
    border-color: var(--color-accent);
    background: var(--color-paper);
    font-weight: var(--font-weight-strong);
  }

  input:focus-visible + span,
  select:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  main {
    display: flex;
    flex-direction: column;
    gap: var(--space-7);
    max-width: var(--content-max-width);
    margin: 0 auto;
    padding: var(--space-6) var(--space-5) var(--space-8);
  }

  .count {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .scrollbar-sample {
    box-sizing: border-box;
    max-inline-size: calc(8 * var(--space-8));
    max-block-size: calc(3 * var(--space-8));
    overflow: auto;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text-muted);
  }

  .scrollbar-sample:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .scrollbar-sample-grid {
    display: grid;
    grid-template-columns: repeat(8, calc(2 * var(--space-7)));
    grid-auto-rows: var(--space-7);
    inline-size: max-content;
  }

  .scrollbar-sample-grid span {
    display: grid;
    place-items: center;
    border-inline-end: var(--border-width) solid var(--color-line);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .entry {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding-top: var(--space-4);
    border-top: var(--border-width) solid var(--color-line);
  }

  h2 {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
    margin: 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
    font-weight: var(--font-weight-strong);
  }

  .area {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
  }
</style>
