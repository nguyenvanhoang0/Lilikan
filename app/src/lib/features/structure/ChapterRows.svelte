<!-- Các dòng Chương của một Quyển hay ngoài Quyển: nhãn, menu ⋯, chuột phải và kéo thả (phiếu P-B79, P-F06; A21 `.chr2`).
     Kéo bằng sự kiện con trỏ vì Tauri giữ kéo thả HTML5 của cửa sổ cho việc thả tệp. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import ContextMenu from "../../ui/overlay/ContextMenu.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { MenuItem } from "../../ui/overlay/menu";
  import { chapterLabel, wordsText, savedText } from "./labels";
  import type { ChapterNumbers } from "./renumber";
  import { dropSpot, type ChapterEntry, type DropSpot } from "./story-order";
  import StageButton from "./StageButton.svelte";
  import { currentStage, outdatedRevision, type Stage } from "./stages";
  import type { ChapterKind, StructureChapter } from "./structure";

  type Side = "before" | "after";

  interface Props {
    // Tên danh sách, đã qua t().
    label: string;
    entries: readonly ChapterEntry<StructureChapter>[];
    numbers: ChapterNumbers;
    kinds: readonly ChapterKind[];
    pubEnabled: boolean;
    readOnly: boolean;
    // Dòng phụ của lệnh mờ: vì chỉ đọc, và vì đã ở đầu hay cuối.
    lockReason: string;
    edgeReasons?: { start: string; end: string } | undefined;
    // Dòng chữ đứng trên mỗi nhóm. Không truyền thì không ghi.
    groupText?: ((after: StructureChapter | null) => string) | undefined;
    // Ô tên thay cho chữ thường, ví dụ liên kết kèm bút sửa.
    name?: Snippet<[StructureChapter]> | undefined;
    onopen: (chapter: StructureChapter) => void;
    // Không truyền thì menu không có «Mở ở khung Phụ».
    onopenaside?: ((chapter: StructureChapter) => void) | undefined;
    onmove: (chapter: StructureChapter) => void;
    // Đặt `chapter` trước hoặc sau `other`; nơi dùng mở xem trước.
    onorder: (
      chapter: StructureChapter,
      side: Side,
      other: StructureChapter,
    ) => void;
    // Không truyền thì menu không có «Lưu trữ» (phiếu P-E33).
    onarchive?: ((chapter: StructureChapter) => void) | undefined;
    // Không truyền thì không có nút nhãn.
    onstage?: ((chapter: StructureChapter, stage: Stage) => void) | undefined;
    // Nhãn vừa chọn mà lõi chưa trả lời.
    sendingStage?: ((id: ChapterId) => Stage | undefined) | undefined;
  }

  let {
    label,
    entries,
    numbers,
    kinds,
    pubEnabled,
    readOnly,
    lockReason,
    edgeReasons,
    groupText,
    name,
    onopen,
    onopenaside,
    onmove,
    onorder,
    onarchive,
    onstage,
    sendingStage,
  }: Props = $props();

  // Con trỏ phải đi quá khoảng này mới là kéo, để bấm thường không thành kéo.
  const DRAG_START_PX = 4;

  let list = $state<HTMLUListElement>();
  let contextRow = $state.raw<StructureChapter>();
  let drag = $state.raw<{
    pointer: number;
    index: number;
    y: number;
    started: boolean;
  } | null>(null);
  // `null` là không có chỗ thả.
  let drop = $state.raw<DropSpot | null>(null);

  const showWords = $derived(
    entries.some((item) => !item.between && item.chapter.word_count !== null),
  );
  // Vạch chèn của chỗ «sau dòng trên» vẽ ở mép trên dòng kề dưới, trừ khi dòng đó thuộc nhóm khác hay không có.
  const mark = $derived.by(() => {
    if (!drop) return null;
    const below = drop.index + 1;
    if (drop.side === "before") return { index: drop.index, end: false };
    return below < entries.length && !entries[below]?.group
      ? { index: below, end: false }
      : { index: drop.index, end: true };
  });

  const nameOf = (chapter: StructureChapter) =>
    chapterLabel(kinds, chapter, numbers.get(chapter.chapter_id) ?? null);
  const fullName = (chapter: StructureChapter) =>
    t("structure.chapter.full", {
      label: nameOf(chapter),
      title: chapter.title,
    });

  export function focusChapter(id: ChapterId): boolean {
    const button = list?.querySelector<HTMLElement>(
      `[data-chapter="${id}"] [data-more] button`,
    );
    button?.focus();
    return button !== null && button !== undefined;
  }

  // Theo mã: danh sách có thể vừa đọc lại trong lúc menu đang mở.
  const indexOf = (chapter: StructureChapter | undefined) =>
    entries.findIndex(
      (item) => item.chapter.chapter_id === chapter?.chapter_id,
    );

  // Lệnh mờ kèm lý do khi có.
  const greyed = (reason: string | undefined) => ({
    disabled: true,
    ...(reason === undefined ? {} : { detail: reason }),
  });

  function commands(
    entry: ChapterEntry<StructureChapter> | undefined,
  ): MenuItem[] {
    const unopenable = entry?.chapter.doc_id === null;
    const locked = readOnly ? greyed(lockReason) : {};
    return [
      { id: "open", label: t("structure.row.open"), disabled: unopenable },
      ...(onopenaside
        ? [
            {
              id: "open_aside",
              label: t("structure.row.open_aside"),
              disabled: unopenable,
            },
          ]
        : []),
      {
        id: "move",
        label: t("structure.row.move"),
        separatorBefore: true,
        ...locked,
      },
      {
        id: "up",
        label: t("structure.row.up"),
        ...(entry?.previous ? {} : greyed(edgeReasons?.start)),
        ...locked,
      },
      {
        id: "down",
        label: t("structure.row.down"),
        ...(entry?.next ? {} : greyed(edgeReasons?.end)),
        ...locked,
      },
      ...(onarchive
        ? [
            {
              id: "archive",
              label: t("structure.row.archive"),
              separatorBefore: true,
              ...locked,
            },
          ]
        : []),
    ];
  }

  function run(command: string, chapter: StructureChapter): void {
    const entry = entries[indexOf(chapter)];
    if (!entry) return;
    const { previous, next } = entry;
    if (command === "open") onopen(chapter);
    else if (command === "open_aside") onopenaside?.(chapter);
    else if (command === "move") onmove(chapter);
    else if (command === "archive") onarchive?.(chapter);
    else if (command === "up" && previous) onorder(chapter, "before", previous);
    else if (command === "down" && next) onorder(chapter, "after", next);
  }

  function rowOf(target: EventTarget | null): StructureChapter | undefined {
    const row =
      target instanceof Element ? target.closest("[data-chapter]") : null;
    const id = row?.getAttribute("data-chapter");
    return entries.find((item) => item.chapter.chapter_id === id)?.chapter;
  }

  // Chạy trước `ContextMenu`: biết menu thuộc dòng nào, và đưa focus vào ⋯ của dòng để đóng menu có chỗ về.
  function beforeContextMenu(event: Event): void {
    const target = event.target as Element;
    if (event instanceof KeyboardEvent) {
      const opens =
        event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey);
      if (!opens) return;
    }
    // Ô đang sửa tên giữ menu dán, chép của chính nó.
    if (target.closest("input")) {
      event.stopPropagation();
      return;
    }
    const row = rowOf(target);
    // Đang ở trong menu đã mở thì không mở thêm menu nữa.
    if (!row || target.closest("[role=menu]")) {
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    contextRow = row;
    if (!target.closest("button")) focusChapter(row.chapter_id);
  }

  function rows(): HTMLElement[] {
    return [
      ...(list?.querySelectorAll<HTMLElement>(
        "[data-chapter], [data-between]",
      ) ?? []),
    ];
  }

  function dropAt(x: number, y: number, index: number): DropSpot | null {
    const box = list?.getBoundingClientRect();
    if (!box) return null;
    if (x < box.left || x > box.right || y < box.top || y > box.bottom)
      return null;
    const boxes = rows().map((row) => row.getBoundingClientRect());
    const at = boxes.filter(({ top, height }) => top + height / 2 < y).length;
    return dropSpot(entries, index, at, y > (boxes[at - 1]?.bottom ?? 0));
  }

  function onpointerdown(event: PointerEvent, index: number): void {
    if (readOnly || event.button !== 0) return;
    if ((event.target as Element).closest("a, button, input, [role=menu]"))
      return;
    drag = {
      pointer: event.pointerId,
      index,
      y: event.clientY,
      started: false,
    };
  }

  function onpointermove(event: PointerEvent): void {
    if (drag?.pointer !== event.pointerId) return;
    if (!drag.started) {
      if (Math.abs(event.clientY - drag.y) < DRAG_START_PX) return;
      list?.setPointerCapture(event.pointerId);
      drag = { ...drag, started: true };
    }
    drop = dropAt(event.clientX, event.clientY, drag.index);
    // Kéo tới mép thì cuộn để thấy dòng kề chỗ thả.
    if (drop === null) return;
    const all = rows();
    const other = drop.side === "before" ? drop.index - 1 : drop.index + 1;
    all[other]?.scrollIntoView({ block: "nearest" });
    all[drop.index]?.scrollIntoView({ block: "nearest" });
  }

  function onpointerup(event: PointerEvent): void {
    if (drag?.pointer !== event.pointerId) return;
    const chapter = entries[drag.index]?.chapter;
    const spot = drag.started ? drop : null;
    stopDrag();
    const other = spot && entries[spot.index]?.chapter;
    if (!chapter || !spot || !other) return;
    // Hộp mở từ kéo thả: focus vào dòng trước để Hủy có chỗ về.
    focusChapter(chapter.chapter_id);
    onorder(chapter, spot.side, other);
  }

  function stopDrag(): void {
    drag = null;
    drop = null;
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || !drag?.started) return;
    event.preventDefault();
    stopDrag();
  }

  function dropText({ index, side }: DropSpot): string {
    const other = entries[index]?.chapter;
    return other
      ? t(`structure.drop.${side}`, { chapter: fullName(other) })
      : "";
  }
</script>

<svelte:window {onkeydown} {onpointerup} onpointercancel={stopDrag} />

{#snippet insertion(index: number)}
  {#if drop && mark?.index === index}
    <span class="insertion" class:end={mark.end} data-insertion>
      <span>{dropText(drop)}</span>
    </span>
  {/if}
{/snippet}

<ul
  bind:this={list}
  aria-label={label}
  class:dragging={drag?.started}
  oncontextmenucapture={beforeContextMenu}
  onkeydowncapture={beforeContextMenu}
  {onpointermove}
>
  {#each entries as entry, index (entry.chapter.chapter_id)}
    {@const { chapter } = entry}
    {@const outdated = outdatedRevision(chapter)}
    {@const number = numbers.get(chapter.chapter_id) ?? null}
    {#if groupText && entry.group}
      <li class="group" data-group>{groupText(entry.group.after)}</li>
    {/if}
    {#if entry.between}
      <li class="between fixed" data-between>
        {@render insertion(index)}
        <span class="number">{number ?? "–"}</span>
        <button
          type="button"
          disabled={chapter.doc_id === null}
          onclick={() => onopen(chapter)}
        >
          {chapter.title}
        </button>
        <small>{t("structure.row.between")}</small>
      </li>
    {:else}
      <li
        data-chapter={chapter.chapter_id}
        class:held={drag?.started && drag.index === index}
        class:fixed={readOnly}
        onpointerdown={(event) => onpointerdown(event, index)}
      >
        {@render insertion(index)}
        <span class="number">{number ?? "–"}</span>
        <span class="name">
          {#if name}{@render name(chapter)}{:else}<b>{chapter.title}</b>{/if}
          {#if chapter.note || outdated}
            <small>
              {chapter.note}
              {#if outdated}
                {@const latest = chapter.revisions.at(-1)}
                {chapter.note ? "· " : ""}{t(
                  outdated.saved_utc_ms === null || !latest
                    ? "structure.row.outdated_older"
                    : "structure.row.outdated",
                  {
                    stage: t(`structure.stage.${currentStage(chapter)}`),
                    marked: savedText(outdated),
                    latest: latest ? savedText(latest) : "",
                  },
                )}
              {/if}
            </small>
          {/if}
        </span>
        {#if onstage}
          <span data-stage>
            <StageButton
              {chapter}
              name={nameOf(chapter)}
              sending={sendingStage?.(chapter.chapter_id)}
              {pubEnabled}
              readOnly={readOnly || chapter.doc_id === null}
              onselect={(stage: Stage) => onstage(chapter, stage)}
            />
          </span>
        {/if}
        {#if showWords}
          <span class="words">
            {chapter.word_count === null ? "" : wordsText(chapter.word_count)}
          </span>
        {/if}
        <span data-more>
          <MenuButton
            items={commands(entry)}
            label={t("structure.row.menu", { chapter: fullName(chapter) })}
            onselect={(id: string) => run(id, chapter)}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 12h.01M12 12h.01M18 12h.01" />
            </svg>
          </MenuButton>
        </span>
      </li>
    {/if}
  {/each}
</ul>

<ContextMenu
  target={list}
  items={commands(entries[indexOf(contextRow)])}
  label={contextRow
    ? t("structure.row.menu", { chapter: fullName(contextRow) })
    : label}
  onselect={(id: string) => {
    if (contextRow) run(id, contextRow);
  }}
/>

<style>
  ul {
    margin: 0;
    padding: 0;
    border-block-start: var(--border-width) solid var(--color-line);
    list-style: none;
  }

  li {
    position: relative;
    display: grid;
    grid-template-columns: minmax(var(--space-6), max-content) minmax(0, 1fr);
    grid-auto-columns: auto;
    grid-auto-flow: column;
    align-items: center;
    gap: var(--space-3);
    /* A21 `.chr2`: dòng cao ít nhất 46 px. */
    min-block-size: calc(var(--control-height) + var(--space-3));
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
    cursor: grab;
    user-select: none;
  }

  li:hover,
  li:focus-within {
    background: color-mix(in srgb, var(--color-selected) 50%, transparent);
  }

  .fixed {
    cursor: default;
  }

  /* Dòng chữ của nhóm không phải một Chương: thấp hơn dòng thường, không sáng khi rê chuột. */
  .group {
    min-block-size: 0;
    grid-template-columns: minmax(0, 1fr);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    cursor: default;
  }

  .group:hover {
    background: none;
  }

  .between .number {
    background: none;
    font-weight: var(--font-weight-regular);
  }

  .between,
  .between button {
    color: var(--color-text-muted);
  }

  .between button {
    justify-self: start;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    text-align: start;
    text-decoration: underline;
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  .between button:disabled {
    cursor: default;
  }

  .between button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .between small {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .dragging,
  .dragging li {
    cursor: grabbing;
  }

  .held {
    opacity: 0.5;
  }

  .number {
    display: grid;
    place-items: center;
    block-size: calc(var(--space-5) + var(--space-1));
    border-radius: var(--radius-control);
    background: var(--color-selected);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    font-variant-numeric: tabular-nums;
  }

  .name b,
  .name small {
    display: block;
    overflow-wrap: anywhere;
  }

  .name b {
    font-weight: var(--font-weight-medium);
  }

  .name small,
  .words {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .words {
    inline-size: var(--space-8);
    text-align: end;
    font-variant-numeric: tabular-nums;
  }

  /* A21 `.chr2 .mb`: nút ⋯ 30 px, không viền. */
  [data-more] :global(.trigger) {
    min-width: 0;
    width: calc(var(--control-height) - var(--space-1) / 2);
    height: calc(var(--control-height) - var(--space-1) / 2);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-text-muted);
  }

  [data-more] :global(.trigger:hover),
  [data-more] :global(.trigger[aria-expanded="true"]) {
    background: var(--color-selected);
    color: var(--color-text);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
  }

  .insertion {
    position: absolute;
    inset-inline: 0;
    inset-block-start: calc(-1 * var(--focus-ring-width));
    z-index: 1;
    border-block-start: var(--focus-ring-width) solid var(--color-accent);
    pointer-events: none;
  }

  .insertion.end {
    inset-block: auto calc(-1 * var(--focus-ring-width));
  }

  .insertion span {
    position: absolute;
    inset-block-start: 0;
    inset-inline-start: var(--space-7);
    padding: 0 var(--space-2);
    border-radius: var(--radius-control);
    background: var(--color-accent);
    color: var(--color-on-accent);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    transform: translateY(-50%);
  }
</style>
