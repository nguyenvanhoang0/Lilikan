<!-- Các dòng Chương và bản thảo của một Quyển: ⋯, chuột phải, Shift+F10 và Delete (phiếu P-B80; A20 `.chr`). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import ContextMenu from "../../ui/overlay/ContextMenu.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { ArchiveChapter, ArchiveDraft } from "./archive";
  import type { ChapterCommand } from "./chapter-command";
  import { ICONS } from "./icons";

  interface Props {
    // Tên danh sách, đã qua t().
    label: string;
    chapters: readonly ArchiveChapter[];
    drafts: readonly ArchiveDraft[];
    readOnly: boolean;
    onselect: (command: ChapterCommand, id: string) => void;
  }

  let { label, chapters, drafts, readOnly, onselect }: Props = $props();

  let list = $state<HTMLUListElement>();
  let contextId = $state<string>();
  const contextChapter = $derived(
    chapters.find((item) => item.id === contextId),
  );

  const items = $derived<(MenuItem & { id: ChapterCommand })[]>([
    { id: "open", label: t("archive.chapter.open") },
    { id: "open_aside", label: t("archive.chapter.open_aside") },
    {
      id: "rename",
      label: t("archive.chapter.rename"),
      disabled: readOnly,
    },
    { id: "move", label: t("archive.chapter.move"), disabled: readOnly },
    {
      id: "archive",
      label: t("archive.chapter.archive"),
      disabled: readOnly,
      separatorBefore: true,
    },
    {
      id: "delete",
      label: t("archive.chapter.delete"),
      shortcut: t("archive.chapter.delete_key"),
      disabled: readOnly,
      danger: true,
      separatorBefore: true,
    },
  ]);

  export function focusChapter(id: string | null): boolean {
    const button = list?.querySelector<HTMLElement>(
      `[data-chapter="${id ?? ""}"] [data-more] button`,
    );
    button?.focus();
    return button !== null && button !== undefined;
  }

  const rowId = (target: Element): string | undefined =>
    target.closest("[data-chapter]")?.getAttribute("data-chapter") ?? undefined;

  // Chạy trước `ContextMenu`: biết menu thuộc dòng nào, và đưa focus vào ⋯ của dòng để đóng menu có chỗ về.
  function beforeContextMenu(event: Event): void {
    const target = event.target as Element;
    const inMenu = target.closest("[role=menu]") !== null;
    const id = rowId(target);
    if (event instanceof KeyboardEvent) {
      if (event.key === "Delete" && !event.repeat) {
        const typing = target.closest("input, textarea, [contenteditable]");
        if (!id || inMenu || typing || isComposing(event)) return;
        event.preventDefault();
        onselect("delete", id);
        return;
      }
      const opens =
        event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey);
      if (!opens) return;
    }
    // Bản thảo chưa có menu ở màn này; đang ở trong menu đã mở thì không mở thêm.
    if (!id || inMenu) {
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    contextId = id;
    if (!target.closest("button")) focusChapter(id);
  }

  const words = (count: number | null): string =>
    count === null
      ? t("archive.volume.no_words")
      : t("archive.volume.words", { count: count.toLocaleString("vi-VN") });
</script>

<ul
  bind:this={list}
  aria-label={label}
  oncontextmenucapture={beforeContextMenu}
  onkeydowncapture={beforeContextMenu}
>
  {#each chapters as chapter (chapter.id)}
    <li data-chapter={chapter.id}>
      <span class="number">{chapter.number}</span>
      <span class="name">
        <b>{chapter.title}</b>
        <small>{chapter.note}</small>
      </span>
      <span class="stage {chapter.stage}">
        {t(`archive.volume.stage.${chapter.stage}`)}
      </span>
      <span class="words">{words(chapter.words)}</span>
      <span data-more>
        <MenuButton
          {items}
          label={t("archive.chapter.menu", { name: chapter.label })}
          onselect={(command: string) =>
            onselect(command as ChapterCommand, chapter.id)}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M6 12h.01M12 12h.01M18 12h.01" />
          </svg>
        </MenuButton>
      </span>
    </li>
  {/each}
  {#each drafts as draft (draft.id)}
    <li>
      <span class="number">
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
          <path d={ICONS.doc} />
        </svg>
      </span>
      <span class="name">
        <b>{draft.title}</b>
        <small>{t("archive.volume.draft")}</small>
      </span>
      <span class="stage planned">{t("archive.volume.draft_stage")}</span>
      <span class="words">{words(draft.words)}</span>
      <span></span>
    </li>
  {/each}
</ul>

<ContextMenu
  target={list}
  {items}
  label={contextChapter
    ? t("archive.chapter.menu", { name: contextChapter.label })
    : label}
  onselect={(command: string) => {
    if (contextChapter) onselect(command as ChapterCommand, contextChapter.id);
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
    display: grid;
    grid-template-columns:
      var(--space-6) minmax(0, 1fr) calc(var(--space-7) * 2) calc(
        var(--space-7) * 2
      )
      var(--control-height);
    align-items: center;
    gap: var(--space-3);
    /* A20 `.chr`: dòng cao ít nhất 46 px. */
    min-block-size: calc(var(--control-height) + var(--space-3));
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  li:hover,
  li:focus-within {
    background: color-mix(in srgb, var(--color-selected) 50%, transparent);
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
  .words,
  .stage {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .stage {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .stage::before {
    box-sizing: border-box;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-pill);
    background: var(--color-accent);
    content: "";
  }

  .stage.writing::before {
    border-color: var(--color-warm);
    background: var(--color-warm);
  }

  .stage.planned::before {
    border-color: currentColor;
    background: transparent;
  }

  .words {
    text-align: end;
    font-variant-numeric: tabular-nums;
  }

  /* A20 `.mb`: nút ⋯ 30 px, không viền. */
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

  /* Hiện khi rê hoặc Tab vào dòng, và khi menu của dòng đang mở. Dùng độ mờ để Tab vẫn tới được nút. */
  li:not(:hover, :focus-within, :has([aria-expanded="true"])) [data-more] {
    opacity: 0;
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .icon {
    stroke-width: 1.8;
  }
</style>
