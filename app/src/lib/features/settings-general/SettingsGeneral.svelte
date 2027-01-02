<!-- Khung trang Cài đặt (A22 mục 2): cột nhóm 272 px và ba nhóm Giao diện, Phím tắt, Trợ giúp. Soạn thảo và Dữ liệu
     nhận nội dung qua props; Soạn thảo của kho đang mở có thêm dòng khôi phục tab ở cuối (phiếu P-E68). -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type { DiagFailureLine } from "../../types/gen/DiagFailureLine";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import AppearanceGroup from "./AppearanceGroup.svelte";
  import HelpGroup from "./HelpGroup.svelte";
  import SearchBox from "./SearchBox.svelte";
  import {
    findSettings,
    GROUPS,
    type AppearanceValues,
    type Group,
    type HelpPage,
    type SettingEntry,
    type SoftwareLicense,
    type StatusItem,
  } from "./settings";
  import type { Bindings } from "./shortcuts";
  import ShortcutsGroup from "./ShortcutsGroup.svelte";
  import type { AppVersion } from "./version";
  import WriteGroup from "./WriteGroup.svelte";

  interface Props {
    group?: Group;
    query?: string;
    backLabel?: string;
    visibleRows?: readonly string[];
    statusItems?: readonly StatusItem[];
    state: ViewState;
    initialQuery: string;
    appearance: AppearanceValues;
    bindings: Bindings;
    licenses: readonly SoftwareLicense[];
    onappearance: (values: AppearanceValues) => void;
    onbindings: (bindings: Bindings) => void;
    onback: () => void;
    // Trang ngoài Cài đặt mà một mục Trợ giúp nói tới (phiếu P-F70).
    onopen?: (page: "archive" | "features") => void;
    readVersion?: () => Promise<AppVersion>;
    readFailures?: () => Promise<readonly DiagFailureLine[]>;
    // Nội dung của hai nhóm do phiếu khác dựng (P-B78, P-B26); nhận cờ khóa lệnh ghi.
    write?: Snippet<[boolean]>;
    data?: Snippet<[boolean]>;
    // Nhóm Công cụ của kho đang mở, kèm dòng vừa chọn ở kết quả tìm (phiếu P-F62); màn mẫu không có nhóm này.
    tools?: Snippet<[boolean, string | undefined]>;
  }

  let {
    group = $bindable<Group>("look"),
    visibleRows,
    statusItems,
    backLabel,
    state: situation,
    initialQuery,
    query = $bindable(untrack(() => initialQuery)),
    appearance,
    bindings,
    licenses,
    onappearance,
    onbindings,
    onback,
    onopen,
    readVersion,
    readFailures,
    write,
    data,
    tools,
  }: Props = $props();

  const ICONS: Record<Group, string> = {
    look: "M12 3a9 9 0 1 0 0 18c1 0 1.6-.8 1.6-1.6 0-.9.7-1.6 1.6-1.6H16a5 5 0 0 0 5-5c0-4-4-7.4-9-7.4Z",
    write: "m4 20 5-1 11-11-4-4L5 15l-1 5ZM14 6l4 4",
    tools: "M4 6h10M4 12h16M4 18h7M17 4v4M11 10v4M14 16v4",
    keys: "M3 7h18v10H3zM7 11h.01M11 11h.01M15 11h.01M8 14h8",
    data: "M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3ZM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3",
    help: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM9.5 9a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .9-1 1.7M12 17h.01",
  };

  const external = $derived(
    visibleRows !== undefined && group === "data" && !query.trim(),
  );
  let content = $state<HTMLElement>();

  // Kho khóa hoặc chỉ đọc: thiết lập mờ đi, Trợ giúp vẫn đọc.
  const locked = $derived(situation === "read_only" || situation === "locked");
  const searching = $derived(query.trim() !== "");
  const results = $derived(
    searching
      ? findSettings(query, t).filter((entry) =>
          // Nhóm Soạn thảo: bản thật tìm ra từng dòng, màn mẫu chỉ tìm ra cả nhóm.
          entry.group === "tools"
            ? tools !== undefined
            : entry.group === "write"
              ? Boolean(entry.id) === Boolean(visibleRows)
              : !visibleRows ||
                entry.group !== "look" ||
                visibleRows.includes(entry.id ?? ""),
        )
      : [],
  );
  const slot = $derived(
    group === "write" ? write : group === "data" ? data : undefined,
  );

  const shownGroups = $derived(
    GROUPS.filter((item) => item !== "tools" || tools !== undefined),
  );
  // Dòng của nhóm Công cụ tự nhận focus sau khi đọc xong kho.
  let toolSetting = $state<string>();

  async function show(next: Group, id?: string) {
    group = next;
    query = "";
    toolSetting = next === "tools" ? id : undefined;
    await tick();
    if (toolSetting !== undefined) return;
    const row = id && content?.querySelector(`[data-setting="${id}"]`);
    // Điều khiển đang khóa không nhận focus; khi đó đứng ở tên thiết lập.
    const target =
      (row &&
        (row.querySelector<HTMLElement>(
          '[data-control] :is(button, input):enabled:not([tabindex="-1"], [aria-disabled="true"])',
        ) ??
          row.querySelector<HTMLElement>("[data-label]"))) ||
      content?.querySelector<HTMLElement>("h2");
    target?.scrollIntoView({ block: "nearest" });
    target?.focus();
  }

  function openPage(page: HelpPage): void {
    if (page === "keys") void show("keys", "filter");
    else if (page === "data") void show("data");
    else onopen?.(page);
  }

  const open = (entry: SettingEntry) => void show(entry.group, entry.id);
</script>

<div
  class="settings"
  class:external
  class:live={!!visibleRows}
  data-settings-general
>
  <aside data-settings-sidebar aria-label={t("settings_general.groups")}>
    <h1>{t("settings_general.title")}</h1>
    <SearchBox
      label={t("settings_general.search")}
      placeholder={t("settings_general.search_placeholder")}
      bind:value={query}
    />
    <nav aria-label={t("settings_general.groups")}>
      {#each shownGroups as item (item)}
        <button
          type="button"
          class="group"
          aria-current={!searching && item === group ? "page" : undefined}
          onclick={() => {
            group = item;
            query = "";
            toolSetting = undefined;
          }}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d={ICONS[item]} />
          </svg>
          <span>
            <strong>{t(`settings_general.group.${item}`)}</strong>
            <small>
              {visibleRows && (item === "keys" || item === "write")
                ? t(`settings_general.${item}.summary`)
                : t(`settings_general.group.${item}.description`)}
            </small>
          </span>
        </button>
      {/each}
    </nav>
    <div class="return">
      <button type="button" class="back" onclick={onback}>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M20 12H4M10 6l-6 6 6 6" />
        </svg>
        {backLabel ?? t("settings_general.back")}
      </button>
    </div>
  </aside>

  {#if !external}<section
      class="content"
      aria-labelledby="settings-general-heading"
      bind:this={content}
    >
      {#if situation === "read_only" || situation === "busy" || situation === "locked"}
        <div class="notice">
          <ViewStateNotice state={situation} />
          {#if locked}
            <p>{t("settings_general.locked")}</p>
          {/if}
        </div>
      {/if}

      <h2 id="settings-general-heading" tabindex="-1">
        {searching
          ? t("settings_general.results", { query: query.trim() })
          : t(`settings_general.group.${group}`)}
      </h2>

      {#if searching}
        <p class="lead" role="status">
          {results.length
            ? t("settings_general.result_count", { count: results.length })
            : t("settings_general.no_result")}
        </p>
        <div class="results">
          {#each results as entry (entry.labelKey)}
            <button type="button" onclick={() => open(entry)}>
              <strong>{t(entry.labelKey)}</strong>
              <small>{t(`settings_general.group.${entry.group}`)}</small>
            </button>
          {/each}
        </div>
      {:else if group === "tools"}
        {#key toolSetting}{@render tools?.(locked, toolSetting)}{/key}
      {:else if group === "write" || group === "data"}
        {#if slot}
          {@render slot(locked)}
          {#if group === "write" && visibleRows}
            <WriteGroup
              values={appearance}
              disabled={locked}
              onchange={onappearance}
            />
          {/if}
        {:else}
          <p class="lead">{t("settings_general.empty_group")}</p>
        {/if}
      {:else}
        <p class="lead">
          {visibleRows && group === "look"
            ? t("settings_general.look.live")
            : visibleRows && group === "keys"
              ? t("settings_general.keys.live")
              : t(`settings_general.${group}.lead`)}
        </p>
        {#if group === "look"}
          <AppearanceGroup
            {visibleRows}
            {statusItems}
            values={appearance}
            disabled={locked}
            onchange={onappearance}
          />
        {:else if group === "keys"}
          <ShortcutsGroup
            live={!!visibleRows}
            {bindings}
            disabled={locked}
            onchange={onbindings}
          />
        {:else}
          <HelpGroup
            live={!!visibleRows}
            {licenses}
            onopen={openPage}
            {readVersion}
            {readFailures}
          />
        {/if}
      {/if}
    </section>{/if}
</div>

<style>
  .settings.live {
    flex: 1;
    min-inline-size: 0;
    min-block-size: calc(100dvh - var(--frame-height));
  }
  .settings.external {
    flex: none;
  }
  .live aside {
    padding-inline: calc(var(--space-3) + var(--space-1) / 2);
  }
  .live .content {
    padding-inline-end: var(--space-4);
  }
  .settings {
    display: flex;
    align-items: stretch;
    min-block-size: calc(var(--space-8) * 9);
  }

  /* 272 px như trang Cài đặt đang chạy. */
  aside {
    box-sizing: border-box;
    flex: 0 0 calc(3 * var(--space-8) + var(--space-7) + var(--space-2));
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-5) var(--space-3) var(--space-3);
    border-inline-end: var(--border-width) solid var(--color-line);
    background: var(--color-bg-side);
  }

  h1 {
    margin: 0 var(--space-2);
    font-family: var(--font-writing);
    font-weight: var(--font-weight-medium);
    font-size: calc(
      var(--font-size-page-title) - var(--space-2) - var(--space-1) / 2
    );
    line-height: 1.15;
  }

  h2 {
    margin: 0;
    font-family: var(--font-ui);
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
    outline: 0;
    overflow-wrap: anywhere;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-1) / 2);
  }

  .group {
    display: flex;
    align-items: center;
    gap: calc(var(--space-2) + var(--space-1) / 2);
    box-sizing: border-box;
    min-block-size: calc(var(--space-7) + var(--space-1) / 2);
    padding: calc(var(--space-3) / 2) calc(var(--space-2) + var(--space-1) / 2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .group:hover,
  .results button:hover {
    background: var(--color-selected);
  }

  .group[aria-current="page"] {
    box-shadow: inset calc(var(--space-3) / 4) 0 var(--color-accent);
    background: var(--color-paper);
  }

  .back {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font: var(--font-weight-medium) var(--font-size-body) /
      var(--line-height-body) var(--font-ui);
    text-align: start;
    cursor: pointer;
  }
  .back:hover {
    background: var(--color-selected);
  }

  .back:focus-visible,
  .group:focus-visible,
  .results button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  svg {
    flex: none;
    inline-size: calc(var(--space-4) + var(--space-1));
    block-size: calc(var(--space-4) + var(--space-1));
    fill: none;
    stroke: var(--color-text-muted);
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  strong {
    font-weight: var(--font-weight-strong);
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .return {
    margin-block-start: auto;
  }

  .content {
    flex: 1;
    min-inline-size: 0;
    padding: var(--space-5) 0 var(--space-8) var(--space-6);
  }

  .notice {
    margin-block-end: var(--space-3);
  }

  .notice p,
  .lead {
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
  }

  .notice p {
    font-size: var(--font-size-secondary);
  }

  .content :global(.block) {
    max-inline-size: calc(13 * var(--space-8) + 2 * var(--space-6));
    margin-block-start: var(--space-5);
  }

  .content :global(.block > h3) {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  .results {
    margin-block-start: var(--space-4);
  }

  .results button {
    display: block;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-block-end: var(--border-width) solid var(--color-line);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }
  @media (width < 840px) {
    .settings.live {
      flex-direction: column;
    }
    .settings.external {
      inline-size: 100%;
    }
    .live aside {
      flex: none;
    }
  }
  /* Sáu nhóm phải vừa cửa sổ thấp, không thì trang có hai thanh cuộn. */
  @media (height < 520px) {
    aside {
      gap: var(--space-2);
      padding-block: var(--space-2);
    }
  }
</style>
