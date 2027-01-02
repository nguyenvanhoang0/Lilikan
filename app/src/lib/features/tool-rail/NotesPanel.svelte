<!--
  Bảng Ghi chú (phiếu P-B64, P-G01; A0 `pIsNote`): thêm, sửa, đánh dấu xong, xóa, gắn lại, tới chỗ gắn, xếp theo đoạn. Cùng
  một thành phần cho cột và cửa sổ lớn, cho bài thật và bài mẫu. Ghi chú có thể nhiều đoạn nên ô nhập là vùng chữ: Enter
  xuống dòng, Ctrl+Enter lưu.
-->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { PARAMS } from "../../types/gen/params";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { NoteBook } from "./note-book";
  import {
    isTooLong,
    noteText,
    placeNotes,
    type Note,
    type PlacedNote,
  } from "./notes";

  interface Props {
    book: NoteBook;
    paragraphIds: readonly string[];
    // Chỗ ghi chú mới sẽ gắn, đã qua t().
    targetLabel: string;
    // Đang bôi chữ: gắn lại được.
    hasSelection: boolean;
    // Không sửa được gì.
    readOnly?: boolean;
    // Lý do chưa thêm, chưa gắn lại được ở bài này, đã qua t().
    blocked?: string;
    onadd: () => Promise<boolean>;
    onrelink?: (note: Note) => void;
    // Vắng thì không có lệnh xóa.
    onremove?: (note: Note) => Promise<boolean>;
    // Vắng thì không có vùng viết để tới.
    ongo?: (note: Note) => void;
    onreread?: () => void;
  }

  let {
    book,
    paragraphIds,
    targetLabel,
    hasSelection,
    readOnly = false,
    blocked,
    onadd,
    onrelink,
    onremove,
    ongo,
    onreread,
  }: Props = $props();

  const LIMIT = PARAMS.ghi_chu.chu_toi_da;
  const formatNumber = (value: number) => value.toLocaleString("vi-VN");
  const id = $props.id();
  let root = $state<HTMLElement>();
  let draftField = $state<HTMLTextAreaElement>();

  const placed = $derived(placeNotes(book.notes ?? [], paragraphIds));
  const rows = $derived(
    book.filter === "open" ? placed.filter(({ note }) => !note.done) : placed,
  );
  const draftTooLong = $derived(isTooLong(book.draft.trim(), LIMIT));
  const editTooLong = $derived(isTooLong(book.editText.trim(), LIMIT));
  const canAdd = $derived(
    blocked === undefined &&
      noteText(book.draft) !== undefined &&
      !draftTooLong,
  );

  const isSaveKey = (event: KeyboardEvent) =>
    event.key === "Enter" &&
    (event.ctrlKey || event.metaKey) &&
    !isComposing(event);

  export function focusDraft(): void {
    draftField?.focus();
  }

  async function add(): Promise<void> {
    if (canAdd && (await onadd())) draftField?.focus();
  }

  function onDraftKey(event: KeyboardEvent): void {
    if (!isSaveKey(event)) return;
    event.preventDefault();
    void add();
  }

  async function startEdit(note: Note): Promise<void> {
    await book.startEdit(note);
    await tick();
    const field = root?.querySelector<HTMLTextAreaElement>("[data-note-edit]");
    field?.focus();
    field?.setSelectionRange(field.value.length, field.value.length);
  }

  const menuOf = (noteId: string) =>
    root?.querySelector<HTMLElement>(
      `[data-note="${noteId}"] button[aria-haspopup="menu"]`,
    );

  // Sửa xong thì focus về nút ⋯ của ghi chú đó, nơi đã mở lệnh Sửa.
  async function leaveEdit(noteId: string): Promise<void> {
    await tick();
    menuOf(noteId)?.focus();
  }

  async function save(noteId: string): Promise<void> {
    if (!editTooLong && (await book.saveEdit())) await leaveEdit(noteId);
  }

  function cancel(noteId: string): void {
    book.cancelEdit();
    void leaveEdit(noteId);
  }

  function onEditKey(event: KeyboardEvent, noteId: string): void {
    if (isSaveKey(event)) {
      event.preventDefault();
      void save(noteId);
    } else if (event.key === "Escape" && !isComposing(event)) {
      // Trong cửa sổ lớn, Esc lúc đang sửa chỉ bỏ phần sửa, không đóng cửa sổ.
      event.preventDefault();
      event.stopPropagation();
      cancel(noteId);
    }
  }

  // Dòng vừa xóa kéo focus theo: sang dòng kế, hết dòng thì về ô ghi chú mới.
  async function remove(note: Note): Promise<void> {
    const at = rows.findIndex((row) => row.note.id === note.id);
    if (!(await onremove?.(note))) return;
    await tick();
    const next = rows.at(Math.min(at, rows.length - 1));
    (next ? menuOf(next.note.id) : draftField)?.focus();
  }

  // Đang lọc «Chưa xong» thì dòng vừa xong biến mất cùng nút đang có focus.
  async function setDone(note: Note): Promise<void> {
    const at = rows.findIndex((row) => row.note.id === note.id);
    if (!(await book.setDone(note.id, !note.done))) return;
    await tick();
    if (rows.some((row) => row.note.id === note.id)) return;
    const next = rows.at(Math.min(at, rows.length - 1));
    (next ? menuOf(next.note.id) : draftField)?.focus();
  }

  function placeLabel({ paragraph, state }: PlacedNote): string {
    if (state === "doc") return t("tool_rail.notes.place_doc");
    return paragraph === undefined
      ? t("tool_rail.notes.place_gone")
      : t("tool_rail.notes.place", { number: paragraph });
  }

  function menuItems({ note, paragraph }: PlacedNote) {
    return [
      { id: "edit", label: t("tool_rail.notes.edit"), disabled: readOnly },
      ...(ongo && note.anchor
        ? [
            {
              id: "go",
              label: t("tool_rail.notes.go_to"),
              disabled: paragraph === undefined,
            },
          ]
        : []),
      ...(onremove
        ? [
            {
              id: "remove",
              label: t("tool_rail.notes.remove"),
              disabled: readOnly,
              danger: true,
              separatorBefore: true,
            },
          ]
        : []),
    ];
  }

  function runMenu(command: string, note: Note): void {
    if (command === "edit") void startEdit(note);
    else if (command === "remove") void remove(note);
    else ongo?.(note);
  }

  // Bấm dấu ở lề: cho thấy đúng dòng rồi đưa focus vào đó.
  $effect(() => {
    const wanted = book.shown;
    if (wanted === undefined || !root || book.notes === null) return;
    untrack(() => {
      void tick().then(() => {
        const row = root?.querySelector<HTMLElement>(
          `[data-note="${CSS.escape(wanted)}"]`,
        );
        row?.scrollIntoView({ block: "nearest" });
        row?.focus({ preventScroll: true });
        book.show(undefined);
      });
    });
  });
</script>

<div class="notes" bind:this={root}>
  {#if book.failure}
    <ErrorState
      error={book.failure.error}
      onretry={book.failure.resend ? () => void book.retry() : undefined}
    />
  {/if}
  {#if readOnly}
    <p class="hint">{t("tool_rail.notes.read_only")}</p>
  {:else}
    <div class="form">
      <label for={`${id}-draft`}>{t("tool_rail.notes.new")}</label>
      <textarea
        id={`${id}-draft`}
        rows="2"
        aria-describedby={`${id}-hint`}
        aria-invalid={draftTooLong || undefined}
        bind:this={draftField}
        bind:value={book.draft}
        onkeydown={onDraftKey}></textarea>
      <Checkbox
        label={t("tool_rail.notes.whole_doc")}
        checked={book.wholeDoc}
        onchange={(checked: boolean) => (book.wholeDoc = checked)}
      />
      <div class="actions">
        <span class="hint" id={`${id}-hint`}>
          {#if draftTooLong}
            {t("tool_rail.notes.too_long", { limit: formatNumber(LIMIT) })}
          {:else if blocked !== undefined}
            {blocked}
          {:else if book.wholeDoc}
            {t("tool_rail.notes.new_for_doc")}
          {:else}
            <!-- Nhãn có cả vùng đang bôi, có thể dài nhiều đoạn. -->
            <span class="excerpt">{targetLabel}</span>
          {/if}
        </span>
        <Button
          variant="primary"
          label={t("tool_rail.notes.add")}
          disabled={!canAdd}
          busy={book.adding}
          onclick={() => void add()}
        />
      </div>
    </div>
  {/if}
  {#if book.readError !== undefined}
    <ErrorState error={book.readError} onretry={onreread} />
  {/if}
  {#if book.notes === null}
    {#if book.readError === undefined}<LoadingState />{/if}
  {:else if placed.length === 0}
    <p class="hint">{t("tool_rail.notes.empty")}</p>
  {:else}
    <div class="filter">
      <SegmentedControl
        label={t("tool_rail.notes.filter")}
        options={[
          { value: "all", label: t("tool_rail.notes.filter_all") },
          {
            value: "open",
            label: t("tool_rail.notes.filter_open", {
              count: formatNumber(book.openCount),
            }),
          },
        ]}
        value={book.filter}
        onchange={(value: "all" | "open") => (book.filter = value)}
      />
    </div>
    {#if rows.length === 0}
      <p class="hint">{t("tool_rail.notes.all_done")}</p>
    {:else}
      <ul aria-label={t("tool_rail.notes.title")}>
        {#each rows as row (row.note.id)}
          {@const { note, state } = row}
          {@const place = placeLabel(row)}
          <li data-note={note.id} data-done={note.done} tabindex="-1">
            {#if book.editing === note.id && !readOnly}
              <div class="form">
                <label for={`${id}-edit`}>
                  {t("tool_rail.notes.edit_label", { place })}
                </label>
                <textarea
                  id={`${id}-edit`}
                  rows="4"
                  data-note-edit
                  aria-invalid={editTooLong || undefined}
                  aria-describedby={editTooLong ? `${id}-long` : undefined}
                  bind:value={book.editText}
                  onkeydown={(event) => onEditKey(event, note.id)}></textarea>
                {#if editTooLong}
                  <span class="hint" id={`${id}-long`}>
                    {t("tool_rail.notes.too_long", {
                      limit: formatNumber(LIMIT),
                    })}
                  </span>
                {/if}
                <div class="actions">
                  <Button
                    label={t("tool_rail.notes.cancel")}
                    onclick={() => cancel(note.id)}
                  />
                  <Button
                    variant="primary"
                    label={t("tool_rail.notes.save")}
                    disabled={noteText(book.editText) === undefined ||
                      editTooLong}
                    onclick={() => void save(note.id)}
                  />
                </div>
              </div>
            {:else}
              <div class="text">
                <p>{note.text}</p>
                {#if note.anchor?.excerpt}
                  <span class="excerpt">
                    {t("tool_rail.notes.excerpt", {
                      text: note.anchor.excerpt,
                    })}
                  </span>
                {/if}
                <small>
                  {state === "changed"
                    ? t("tool_rail.notes.place_changed", { place })
                    : place}
                </small>
                {#if onrelink && !readOnly && (state === "changed" || state === "lost")}
                  <div class="relink">
                    <Button
                      label={t("tool_rail.notes.relink")}
                      disabled={blocked !== undefined || !hasSelection}
                      onclick={() => onrelink(note)}
                    />
                    {#if blocked !== undefined || !hasSelection}
                      <span class="hint">
                        {blocked ?? t("tool_rail.notes.relink_hint")}
                      </span>
                    {/if}
                  </div>
                {/if}
              </div>
              <Button
                label={note.done
                  ? t("tool_rail.notes.reopen")
                  : t("tool_rail.notes.done")}
                disabled={readOnly}
                onclick={() => void setDone(note)}
              />
              <MenuButton
                label={t("tool_rail.notes.menu", { place })}
                items={menuItems(row)}
                onselect={(command: string) => runMenu(command, note)}
              >
                <span aria-hidden="true">⋯</span>
              </MenuButton>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</div>

<style>
  .notes {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    /* Viền focus của ô nhập không bị vùng cuộn cắt. */
    padding-block: var(--space-1);
  }

  .form {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  label {
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
  }

  textarea {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    resize: vertical;
  }

  textarea:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
  }

  .filter {
    align-self: start;
  }

  .hint,
  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .actions .hint {
    flex: 1;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding-block: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  li:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .text {
    flex: 1;
    min-inline-size: 0;
  }

  li[data-done="true"] p {
    color: var(--color-text-muted);
    text-decoration: line-through;
  }

  .excerpt {
    display: -webkit-box;
    overflow: hidden;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .relink {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-block-start: var(--space-2);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }
</style>
