<!-- Trang «Thư viện chức năng» (phiếu P-F70, ca 11; F9 mục 1): chỉ là danh mục, chưa đếm số lần dùng. Đọc được khi kho
     chưa mở; lúc đó chưa biết công cụ nào đang tắt và chưa mở được trang nào. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import {
    findFeatures,
    groupKey,
    needsStory,
    needsWriting,
    type FeatureEntry,
  } from "./feature-library";
  import SearchBox from "./SearchBox.svelte";

  interface Props {
    closed?: boolean;
    // Truyện để xét công cụ đang bật hay tắt; trống khi Thư viện chưa có Truyện.
    stories?: readonly { readonly id: string; readonly title: string }[];
    story?: string | null;
    onstory?: (id: string) => void;
    // Đã có bài đang viết để về; chưa đọc xong thì coi như có, lúc bấm sẽ đọc lại.
    hasWriting?: boolean;
    // Mã công tắc đang tắt.
    off?: readonly string[];
    onopen?: (entry: FeatureEntry) => void;
    // Mở Bộ công cụ ở đúng công cụ; tác giả tự bật ở đó.
    onenable?: (entry: FeatureEntry) => void;
    onback: () => void;
  }

  let {
    closed = false,
    stories = [],
    story = null,
    onstory,
    hasWriting = true,
    off = [],
    onopen,
    onenable,
    onback,
  }: Props = $props();

  const id = $props.id();
  let query = $state("");
  const groups = $derived(findFeatures(query, t));
  const count = $derived(
    groups.reduce((sum, { entries }) => sum + entries.length, 0),
  );
  const text = (key: string, values?: Record<string, string | number>) =>
    t(`settings_general.features.${key}`, values);

  function blocked(entry: FeatureEntry): string | null {
    if (closed) return t("settings_general.help.needs_vault");
    if (needsWriting(entry) && !hasWriting) return text("needs_writing");
    return needsStory(entry) && story === null ? text("needs_story") : null;
  }
</script>

<article class="features" aria-labelledby={`${id}-title`} data-feature-library>
  <div>
    <Button label={text("back")} onclick={onback} />
  </div>
  <h1 id={`${id}-title`} tabindex="-1">{text("title")}</h1>
  <p class="lead">{text("lead")}</p>
  <div class="filters">
    <div class="search">
      <SearchBox
        label={text("filter")}
        placeholder={text("filter")}
        bind:value={query}
      />
    </div>
    {#if stories.length > 0 && story !== null}
      <Dropdown
        label={text("story")}
        options={stories.map(({ id: value, title }) => ({
          value,
          label: title,
        }))}
        value={story}
        onchange={onstory}
      />
    {/if}
  </div>
  <p class="count" role="status">
    {count > 0 ? text("count", { count }) : text("none")}
  </p>
  {#each groups as group (group.id)}
    <section aria-labelledby={`${id}-${group.id}`}>
      <h2 id={`${id}-${group.id}`}>{t(groupKey(group.id))}</h2>
      <ul>
        {#each group.entries as entry (entry.id)}
          {@const name = t(entry.nameKey)}
          {@const reason = blocked(entry)}
          {@const disabled = !closed && off.includes(entry.feature ?? "")}
          <li data-feature-entry={entry.id}>
            <div class="text">
              <strong>{name}</strong>
              {#if disabled}<span class="off">{text("off")}</span>{/if}
              <p>{text(entry.id)}</p>
              <p class="place">{text(`${entry.id}.place`)}</p>
            </div>
            <div class="control">
              {#if disabled}
                <button
                  type="button"
                  aria-label={text("enable_name", { name })}
                  onclick={() => onenable?.(entry)}
                >
                  {text("enable")}
                </button>
              {:else}
                <!-- Vẫn nhận focus khi mờ, để nghe được lý do. -->
                <button
                  type="button"
                  aria-label={text("open_name", { name })}
                  aria-disabled={reason !== null || undefined}
                  aria-describedby={reason ? `${id}-${entry.id}` : undefined}
                  onclick={() => {
                    if (reason === null) onopen?.(entry);
                  }}
                >
                  {text("open")}
                </button>
                {#if reason}<small id={`${id}-${entry.id}`}>
                    {reason}
                  </small>{/if}
              {/if}
            </div>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</article>

<style>
  .features {
    max-inline-size: calc(13 * var(--space-8) + 2 * var(--space-6));
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text);
  }

  h1 {
    margin: var(--space-3) 0 0;
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
    outline: 0;
  }

  h2 {
    margin: var(--space-5) 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin-block-start: var(--space-4);
  }

  .search {
    flex: 1 1 calc(3 * var(--space-8));
  }

  .lead,
  .count {
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-3) 0 var(--space-3) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .text {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  strong {
    font-weight: var(--font-weight-strong);
  }

  .text p {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .text .place,
  small,
  .off {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .off {
    margin-inline-start: var(--space-2);
  }

  .control {
    display: flex;
    flex: none;
    flex-direction: column;
    align-items: flex-end;
    gap: var(--space-1);
  }

  .control button {
    min-block-size: var(--control-height);
    padding: 0 var(--space-4);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: var(--font-weight-medium) var(--font-size-body) /
      var(--line-height-body) var(--font-ui);
    cursor: pointer;
  }

  .control button[aria-disabled="true"] {
    border-color: var(--color-line);
    background: var(--color-bg);
    color: var(--color-text-muted);
    cursor: default;
  }

  .control button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
