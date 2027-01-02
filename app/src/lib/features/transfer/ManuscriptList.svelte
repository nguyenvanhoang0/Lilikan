<!-- Danh sách các Chương sẽ nhập (phiếu P-F66, ca 3, 8d, 8e, 10): bấm tên để sửa, ⋯ hay chuột phải để gộp, bỏ, đổi chỗ;
     bấm đúp hoặc Enter xem đoạn đầu. Cả danh sách là một điểm dừng Tab, ↑ ↓ đi từng dòng, và chỉ vẽ dòng đang thấy. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { FileImportPreview } from "../../types/gen/FileImportPreview";
  import { PARAMS } from "../../types/gen/params";
  import Button from "../../ui/basic/Button.svelte";
  import { nextIndex } from "../../ui/basic/roving";
  import Floating from "../../ui/overlay/Floating.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuList from "../../ui/overlay/MenuList.svelte";
  import { pointBox, type Box } from "../../ui/overlay/placement";
  import {
    moved,
    unmerged,
    withRow,
    withVolume,
    type ManuscriptEdits,
    type ManuscriptRow,
  } from "./manuscript";
  import { countText, rowPlace, rowTitle } from "./manuscript-labels";
  import {
    EXCERPT_HEIGHT,
    HEAD_HEIGHT,
    linesOf,
    ROW_HEIGHT,
    rowKey,
    visibleLines,
    volumeKey,
    type Line,
  } from "./manuscript-layout";
  import { volumeName } from "./manuscript-target";

  interface Props {
    preview: FileImportPreview;
    rows: readonly ManuscriptRow[];
    edits: ManuscriptEdits;
    // Việc đang chạy thì danh sách chỉ để xem.
    locked: boolean;
    busy: boolean;
    onedit: (edits: ManuscriptEdits) => void;
  }

  let { preview, rows, edits, locked, busy, onedit }: Props = $props();

  let scroller = $state<HTMLDivElement>();
  let viewport = $state(0);
  let scrollTop = $state(0);
  let opened = $state<number | null>(null);
  // Dòng giữ điểm dừng Tab.
  let cursor = $state<string | null>(null);
  let renaming = $state<{ key: string; text: string } | null>(null);
  let input = $state<HTMLInputElement>();
  let menu = $state.raw<{
    row: ManuscriptRow;
    anchor: HTMLElement | Box;
  } | null>(null);

  const lines = $derived(linesOf(rows, opened));
  const last = $derived(lines.at(-1));
  const height = $derived(last ? last.top + last.height : 0);
  const stop = $derived(
    lines.some(({ key }) => key === cursor) ? cursor : (lines[0]?.key ?? null),
  );
  // Danh sách vừa ngắn đi thì trình duyệt chỉnh chỗ cuộn ở khung hình sau.
  const offset = $derived(Math.min(scrollTop, Math.max(0, height - viewport)));
  const drawn = $derived(visibleLines(lines, offset, viewport, stop));
  const counts = $derived.by(() => {
    const found: Record<number, number> = {};
    for (const { volume, number } of rows)
      if (volume !== null && number !== null)
        found[volume] = (found[volume] ?? 0) + 1;
    return found;
  });

  const titleOfVolume = (index: number) =>
    edits.volumes[index] ?? preview.volumes[index] ?? "";

  const firstLine = (excerpt: string) =>
    excerpt.split("\n").find((text) => text.trim() !== "") ?? "";

  function textOf(line: Line): string {
    return "row" in line ? line.row.title : titleOfVolume(line.volume);
  }

  function reveal(key: string): void {
    const line = lines.find((item) => item.key === key);
    if (!scroller || !line) return;
    const bottom = line.top + line.height;
    if (line.top < scroller.scrollTop) scroller.scrollTop = line.top;
    else if (bottom > scroller.scrollTop + scroller.clientHeight)
      scroller.scrollTop = bottom - scroller.clientHeight;
    scrollTop = scroller.scrollTop;
  }

  async function focusLine(key: string): Promise<void> {
    cursor = key;
    await tick();
    reveal(key);
    await tick();
    scroller
      ?.querySelector<HTMLElement>(`[data-line="${key}"]`)
      ?.focus({ preventScroll: true });
  }

  // Lựa chọn khác có thể làm nút vừa bấm biến mất: nơi dùng đưa focus về đây.
  export function focus(): void {
    if (stop !== null) void focusLine(stop);
  }

  async function rename(line: Line): Promise<void> {
    if (locked) return;
    cursor = line.key;
    renaming = { key: line.key, text: textOf(line) };
    await tick();
    input?.focus();
    input?.select();
  }

  function saveName(line: Line, refocus: boolean): void {
    if (renaming?.key !== line.key) return;
    // Lõi từ chối ký tự điều khiển: tab, xuống dòng trong chữ dán vào thành dấu cách.
    const text = renaming.text.replace(/[\p{Cc}\u2028\u2029]/gu, " ").trim();
    renaming = null;
    if (text !== textOf(line))
      onedit(
        "row" in line
          ? withRow(edits, line.row.index, { title: text })
          : withVolume(edits, line.volume, text),
      );
    if (refocus) void focusLine(line.key);
  }

  function onnamekey(event: KeyboardEvent, line: Line): void {
    event.stopPropagation();
    if (isComposing(event)) return;
    if (event.key === "Enter") {
      event.preventDefault();
      saveName(line, true);
    } else if (event.key === "Escape") {
      event.preventDefault();
      renaming = null;
      void focusLine(line.key);
    }
  }

  function toggle(row: ManuscriptRow): void {
    opened = opened === row.index ? null : row.index;
    cursor = rowKey(row.index);
  }

  const menuItems = $derived.by((): MenuItem[] => {
    if (menu === null) return [];
    const { row } = menu;
    const item = (id: string, disabled = false): MenuItem => ({
      id,
      label: t(`transfer.manuscript.action.${id}`),
      disabled,
    });
    if (row.dropped) return [item("restore"), item("preview")];
    const { kind } = row.chapter;
    const special = kind === "draft" || kind === "unnumbered";
    return [
      { ...item("rename"), shortcut: "F2" },
      { ...item("preview"), shortcut: "Enter" },
      ...(special ? [item(row.kind === kind ? "chapter" : kind)] : []),
      { ...item("merge", !row.canMerge), separatorBefore: true },
      ...(row.parts.length > 1 ? [item("split")] : []),
      item("raise", !row.canRaise),
      item("lower", !row.canLower),
      { ...item("discard_row"), separatorBefore: true },
    ];
  });

  function run(id: string, row: ManuscriptRow): void {
    const { index } = row;
    let target = index;
    if (id === "rename") {
      const line = lines.find(({ key }) => key === rowKey(index));
      if (line) void rename(line);
      return;
    }
    if (id === "preview") toggle(row);
    else if (id === "merge") {
      target = rows[rows.indexOf(row) - 1]?.index ?? index;
      onedit(withRow(edits, index, { merged: true }));
    } else if (id === "split") onedit(unmerged(edits, row));
    else if (id === "raise") onedit(moved(edits, rows, index, -1));
    else if (id === "lower") onedit(moved(edits, rows, index, 1));
    else if (id === "discard_row" || id === "restore")
      onedit(withRow(edits, index, { dropped: id === "discard_row" }));
    else
      onedit(
        withRow(edits, index, {
          kind: id === "chapter" ? "main" : row.chapter.kind,
        }),
      );
    void focusLine(rowKey(target));
  }

  function openMenu(row: ManuscriptRow, anchor: HTMLElement | Box): void {
    if (locked) return;
    cursor = rowKey(row.index);
    menu = { row, anchor };
  }

  // Đóng menu rồi mới chạy lệnh: lệnh tự đưa focus về đúng hàng.
  function closeMenu(id: string | null): void {
    const row = menu?.row;
    menu = null;
    if (!row) return;
    if (id === null) void focusLine(rowKey(row.index));
    else run(id, row);
  }

  function onkeydown(event: KeyboardEvent, line: Line): void {
    // Phím của nút bên trong thuộc về nút đó, trừ các phím đi lại.
    const own = event.target === event.currentTarget;
    if (isComposing(event) || event.altKey || event.metaKey || event.ctrlKey)
      return;
    const at = lines.indexOf(line);
    const next = nextIndex(event.key, at, lines.length, "vertical");
    if (next !== null) {
      event.preventDefault();
      const key = lines[next]?.key;
      if (key !== undefined) void focusLine(key);
      return;
    }
    if (event.key === "F2") {
      event.preventDefault();
      if (!("row" in line) || !line.row.dropped) void rename(line);
    } else if (own && event.key === "Enter") {
      event.preventDefault();
      if ("row" in line) toggle(line.row);
      else void rename(line);
    } else if (
      "row" in line &&
      (event.key === "ContextMenu" || (event.shiftKey && event.key === "F10"))
    ) {
      event.preventDefault();
      const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
      openMenu(line.row, pointBox(box.left, box.top + ROW_HEIGHT));
    }
  }
</script>

{#snippet name(line: Line, shown: string)}
  {#if renaming?.key === line.key}
    <input
      bind:this={input}
      bind:value={renaming.text}
      type="text"
      autocomplete="off"
      maxlength={PARAMS.thu_vien.ten_toi_da}
      aria-label={t("transfer.manuscript.rename", { title: shown })}
      onkeydown={(event) => onnamekey(event, line)}
      onblur={() => saveName(line, false)}
    />
  {:else if locked || ("row" in line && line.row.dropped)}
    <span class="name fixed">{shown}</span>
  {:else}
    <button
      type="button"
      class="name"
      tabindex={stop === line.key ? 0 : -1}
      title={t("ui.basic.editable_title.hint")}
      onclick={() => void rename(line)}
    >
      {shown}
    </button>
  {/if}
{/snippet}

<div
  class="list"
  role="grid"
  aria-label={t("transfer.manuscript.list")}
  aria-rowcount={lines.length}
  aria-busy={busy}
  bind:this={scroller}
  bind:clientHeight={viewport}
  onscroll={(event) => (scrollTop = event.currentTarget.scrollTop)}
  data-manuscript-list
>
  <div class="space" role="presentation" style:block-size={`${height}px`}>
    {#each drawn as line (line.key)}
      {#if "row" in line}
        {@const { row } = line}
        {@const shown = rowTitle(row)}
        <div
          class="row"
          class:dropped={row.dropped}
          role="row"
          aria-rowindex={lines.indexOf(line) + 1}
          aria-expanded={line.open}
          tabindex={stop === line.key ? 0 : -1}
          data-line={line.key}
          style:inset-block-start={`${line.top}px`}
          style:block-size={`${line.height}px`}
          onfocusin={() => (cursor = line.key)}
          onkeydown={(event) => onkeydown(event, line)}
          ondblclick={(event) => {
            if (!(event.target as Element).closest("button, input"))
              toggle(row);
          }}
          oncontextmenu={(event) => {
            if ((event.target as Element).closest("input")) return;
            event.preventDefault();
            void focusLine(line.key);
            openMenu(row, pointBox(event.clientX, event.clientY));
          }}
        >
          <div class="cells" style:block-size={`${ROW_HEIGHT}px`}>
            <span class="place" role="gridcell">{rowPlace(row)}</span>
            <span class="title" role="gridcell">
              {@render name(line, shown)}
              <span class="first">{firstLine(row.chapter.excerpt)}</span>
            </span>
            <span class="note" role="gridcell">
              {#if row.parts.length > 1}
                {t("transfer.manuscript.merged", {
                  count: row.parts.length - 1,
                })}
              {:else if row.chapter.title_exists && !row.dropped && row.title === row.chapter.title}
                {t("transfer.manuscript.title_exists")}
              {/if}
            </span>
            <span class="words" role="gridcell">
              {t("transfer.manuscript.words", {
                count: countText(
                  row.parts.reduce(
                    (sum, part) => sum + (preview.chapters[part]?.words ?? 0),
                    0,
                  ),
                ),
              })}
            </span>
            <span class="more" role="gridcell">
              {#if row.dropped}
                <Button
                  label={t("transfer.manuscript.action.restore")}
                  disabled={locked}
                  onclick={() => run("restore", row)}
                />
              {:else}
                <button
                  type="button"
                  class="dots"
                  aria-haspopup="menu"
                  aria-expanded={menu?.row.index === row.index}
                  aria-label={t("transfer.manuscript.column.more", {
                    title: shown,
                  })}
                  tabindex={stop === line.key ? 0 : -1}
                  disabled={locked}
                  onclick={(event) => openMenu(row, event.currentTarget)}
                >
                  ⋯
                </button>
              {/if}
            </span>
          </div>
          {#if line.open}
            <div
              class="excerpt"
              role="gridcell"
              style:block-size={`${EXCERPT_HEIGHT}px`}
            >
              {row.chapter.excerpt || t("transfer.manuscript.excerpt_empty")}
            </div>
          {/if}
        </div>
      {:else}
        <div
          class="row head"
          role="row"
          aria-rowindex={lines.indexOf(line) + 1}
          tabindex={stop === line.key ? 0 : -1}
          data-line={volumeKey(line.volume)}
          style:inset-block-start={`${line.top}px`}
          style:block-size={`${HEAD_HEIGHT}px`}
          onfocusin={() => (cursor = line.key)}
          onkeydown={(event) => onkeydown(event, line)}
        >
          <div class="cells" style:block-size={`${HEAD_HEIGHT}px`}>
            <span class="title" role="gridcell">
              {@render name(
                line,
                volumeName(line.volume, titleOfVolume(line.volume)),
              )}
            </span>
            <span class="words" role="gridcell">
              {t("transfer.manuscript.volume_count", {
                count: countText(counts[line.volume] ?? 0),
              })}
            </span>
          </div>
        </div>
      {/if}
    {/each}
  </div>
</div>

<Floating
  open={menu !== null}
  anchor={menu?.anchor}
  returnFocus={undefined}
  onDismiss={() => (menu = null)}
>
  {#if menu !== null}
    {@const { row } = menu}
    <MenuList
      items={menuItems}
      label={t("transfer.manuscript.column.more", { title: rowTitle(row) })}
      start="first"
      onclose={() => closeMenu(null)}
      onselect={closeMenu}
    />
  {/if}
</Floating>

<style>
  .list {
    position: relative;
    overflow-y: auto;
    /* Khoảng mười dòng; cửa sổ thấp thì nhỏ hơn để hàng nút còn thấy. */
    max-block-size: max(
      calc(var(--space-6) * 6),
      min(calc(var(--space-6) * 15), 50vh)
    );
    margin-block: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
  }

  .space {
    position: relative;
  }

  .row {
    position: absolute;
    inset-inline: 0;
    box-sizing: border-box;
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .row:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .cells {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    box-sizing: border-box;
    padding-inline: var(--space-3);
  }

  .head {
    background: var(--color-bg-side);
    font-weight: var(--font-weight-strong);
  }

  .place {
    flex: none;
    inline-size: calc(var(--space-6) * 3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .title {
    display: flex;
    flex: 1;
    align-items: baseline;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .name {
    flex: 0 1 auto;
    overflow: hidden;
    max-inline-size: 60%;
    padding: var(--space-1);
    border: none;
    border-radius: var(--radius-control);
    background: none;
    color: var(--color-text);
    font: inherit;
    text-align: start;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  button.name {
    cursor: text;
  }

  button.name:hover {
    background: var(--color-selected);
  }

  .name:focus-visible,
  .dots:focus-visible,
  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: 0;
  }

  .head .name {
    max-inline-size: 100%;
  }

  input {
    flex: 1;
    min-inline-size: 0;
    block-size: var(--control-height);
    box-sizing: border-box;
    padding-inline: var(--space-2);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  .first {
    flex: 1 1 0;
    overflow: hidden;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .note,
  .words {
    flex: none;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    white-space: nowrap;
  }

  .more {
    display: flex;
    flex: none;
    justify-content: flex-end;
    min-inline-size: var(--control-height);
  }

  .dots {
    inline-size: var(--control-height);
    block-size: var(--control-height);
    border: none;
    border-radius: var(--radius-control);
    background: none;
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  .dots:hover {
    background: var(--color-selected);
  }

  .dropped .name {
    color: var(--color-text-muted);
    text-decoration: line-through;
  }

  .excerpt {
    overflow-y: auto;
    box-sizing: border-box;
    padding: 0 var(--space-4) var(--space-3)
      calc(var(--space-6) * 3 + var(--space-5) + var(--space-1));
    color: var(--color-text-soft);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-body);
    white-space: pre-line;
  }
</style>
