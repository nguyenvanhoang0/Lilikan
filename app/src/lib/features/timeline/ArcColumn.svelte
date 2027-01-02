<!-- Cột Arc (phiếu P-B70; A25 `.vcol`): phạm vi, tìm, danh sách, tạo mới. Bấm một Arc để tô danh sách theo Arc đó. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { TlArc } from "../../types/gen/TlArc";
  import Button from "../../ui/basic/Button.svelte";
  import Switch from "../../ui/basic/Switch.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { arcSummary, matchesQuery, shownName } from "./labels";
  import MoreButton from "./MoreButton.svelte";
  import type { Board } from "./timeline";

  interface Props {
    board: Board;
    // Đã lọc theo phạm vi và xếp theo thứ tự kể.
    arcs: readonly TlArc[];
    // ID Quyển đang lọc; null là cả Truyện.
    scope: string | null;
    selected: string | null;
    // Chữ ở ô tìm; nơi dùng xóa khi Arc vừa lưu không khớp.
    query: string;
    writable: boolean;
    // Timeline chỉ bật ở vài Quyển: cột mờ kèm câu nói vì sao.
    off?: boolean;
    // Danh sách chỉ hiện thành viên của Arc đang chọn (phiếu P-F27).
    only: boolean;
    ononly: (on: boolean) => void;
    // Mã loại cảnh đang lọc; rỗng là mọi loại.
    type: string;
    ontype: (typeCode: string) => void;
    onscope: (volumeId: string | null) => void;
    onselect: (arcId: string) => void;
    oncreate: () => void;
    onedit: (arc: TlArc) => void;
    onarchive: (arc: TlArc) => void;
    onclose: () => void;
  }

  let {
    board,
    arcs,
    scope,
    selected,
    query = $bindable(),
    writable,
    off = false,
    only,
    ononly,
    type,
    ontype,
    onscope,
    onselect,
    oncreate,
    onedit,
    onarchive,
    onclose,
  }: Props = $props();

  const inStory = $derived(board.timeline.kind === "story");
  const visible = $derived(
    arcs.filter(({ title }) => matchesQuery(title, query)),
  );
  const current = $derived(arcs.find(({ arc_id }) => arc_id === selected));
  const volumes = $derived([
    { value: "", label: t("timeline.arc.whole_story") },
    ...board.volumes.map(({ volume_id, title }) => ({
      value: volume_id,
      label: title,
    })),
  ]);
  const types = $derived([
    { value: "", label: t("timeline.scene.type_any") },
    ...board.scene_types.map(({ type_code, name }) => ({
      value: type_code,
      label: name,
    })),
  ]);
  const menu = $derived([
    { id: "edit", label: t("timeline.arc.edit") },
    {
      id: "archive",
      label: t("timeline.arc.archive"),
      danger: true,
      separatorBefore: true,
    },
  ]);
</script>

<aside aria-label={t("timeline.arc.title")} data-arc-column>
  <div class="head">
    <div>
      <h2>{t("timeline.arc.title")}</h2>
      <small>
        {inStory ? board.timeline.name : t("timeline.arc.shared")}
      </small>
    </div>
    <span data-arc-close>
      <Button
        icon={cross}
        iconOnly
        label={t("timeline.arc.close")}
        onclick={onclose}
      />
    </span>
  </div>
  {#if off}<p role="status" data-arcs-off>{t("timeline.off.arcs")}</p>{/if}
  {#if inStory && board.volumes.length > 0}
    <Dropdown
      label={t("timeline.arc.scope")}
      options={volumes}
      value={scope ?? ""}
      onchange={(value: string) => onscope(value || null)}
    />
  {/if}
  <input
    type="search"
    aria-label={t("timeline.arc.search")}
    placeholder={t("timeline.arc.search")}
    spellcheck="false"
    bind:value={query}
  />
  {#if board.arcs.length === 0}
    <p>{t("timeline.arc.none")}</p>
  {:else if visible.length === 0}
    <p role="status">{t("timeline.arc.no_match")}</p>
  {/if}
  <ul>
    {#each visible as arc (arc.arc_id)}
      <li class:selected={arc.arc_id === selected} data-arc={arc.arc_id}>
        <button
          type="button"
          class="pick"
          aria-pressed={arc.arc_id === selected}
          onclick={() => onselect(arc.arc_id)}
        >
          <b>{shownName(arc.title)}</b>
          <small>{arcSummary(board, arc.arc_id, scope)}</small>
        </button>
        <MoreButton
          label={t("timeline.arc.menu", { name: shownName(arc.title) })}
          items={menu}
          disabled={!writable}
          onselect={(id: string) =>
            id === "edit" ? onedit(arc) : onarchive(arc)}
        />
      </li>
    {/each}
  </ul>
  {#if board.scene_types.length > 0}
    <Dropdown
      label={t("timeline.scene.type")}
      options={types}
      value={type}
      onchange={ontype}
    />
  {/if}
  {#if current}
    <Switch label={t("timeline.arc.only")} checked={only} onchange={ononly} />
  {/if}
  <div class="foot">
    <span>
      {#if current}
        {t("timeline.arc.current", { name: shownName(current.title) })}
      {:else if board.arcs.length > 0}
        {t(inStory ? "timeline.arc.choose" : "timeline.arc.choose_here")}
      {/if}
    </span>
    <span data-add-arc>
      <Button
        icon={plus}
        label={t("timeline.arc.add")}
        variant="primary"
        disabled={!writable}
        onclick={oncreate}
      />
    </span>
  </div>
</aside>

{#snippet plus()}
  <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
{/snippet}

{#snippet cross()}
  <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6 6 18" /></svg>
{/snippet}

<style>
  /* 300 px như đặc tả của bảng A25 (CSS của bản sao vẽ 320 px). */
  aside {
    box-sizing: border-box;
    position: sticky;
    inset-block-start: 0;
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-2);
    inline-size: calc(var(--space-6) * 9 + var(--space-3));
    block-size: calc(100vh - var(--frame-height));
    padding: var(--space-4) var(--space-3);
    border-inline-start: var(--border-width) solid var(--color-line);
    background: var(--color-chrome);
    overflow: auto;
  }

  .head,
  .foot,
  li {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .head > div,
  .foot > span:first-child {
    flex: 1;
    min-inline-size: 0;
  }

  /* `.btn.ghost`: nút đóng không viền. */
  [data-arc-close] :global(button) {
    border: 0;
    background: transparent;
  }

  [data-arc-close] :global(button:hover) {
    background: var(--color-selected);
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  p {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  small,
  .foot > span:first-child {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }

  input {
    box-sizing: border-box;
    flex: none;
    inline-size: 100%;
    block-size: var(--control-height);
    padding-inline: var(--space-3);
    border: var(--border-width) solid var(--color-text-muted);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
  }

  input::placeholder {
    color: var(--color-text-muted);
  }

  input:focus-visible,
  .pick:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-1) + var(--space-1) / 2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    padding: var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  li.selected {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  .pick {
    flex: 1;
    min-inline-size: 0;
    padding: calc(var(--space-1) / 2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  b,
  .pick small {
    display: block;
    overflow-wrap: anywhere;
  }

  b {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  .foot {
    align-items: center;
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }
</style>
