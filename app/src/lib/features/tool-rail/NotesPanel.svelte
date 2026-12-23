<!--
  Bảng Ghi chú (phiếu P-B64; A0 `pIsNote`): thêm, sửa, tới chỗ gắn, xếp theo đoạn. Cùng một thành phần cho cột
  và cửa sổ lớn. Ghi chú có thể nhiều đoạn nên ô nhập là vùng chữ: Enter xuống dòng, Ctrl+Enter lưu.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { notesHost, toolHost } from "./context";
  import { NoteBook } from "./note-book";
  import { noteText, placeNotes, type ParagraphNote } from "./notes";
  import { SAMPLE_PARAGRAPH_IDS, sampleNotes } from "./sample";

  let { params }: FeatureViewProps = $props();

  const id = $props.id();
  const host = notesHost();
  const tools = toolHost();
  let root = $state<HTMLElement>();
  let draftField = $state<HTMLTextAreaElement>();

  const situation = $derived(viewState(params));
  const readOnly = $derived(
    situation === "read_only" || situation === "busy" || situation === "locked",
  );
  // Mở riêng ở `#/p/notes` thì không có vùng viết: dùng sổ mẫu và danh sách đoạn mẫu.
  const ownBook = $derived(
    host ? undefined : new NoteBook(sampleNotes(situation)),
  );
  const book = $derived(host?.book ?? ownBook ?? new NoteBook([]));
  const paragraphIds = $derived(host?.paragraphIds ?? SAMPLE_PARAGRAPH_IDS);
  const placed = $derived(placeNotes(book.notes, paragraphIds));
  const target = $derived(host?.caretParagraph ?? paragraphIds[0]);
  const targetLabel = $derived(
    t("tool_rail.notes.new_for", {
      number: target === undefined ? 1 : paragraphIds.indexOf(target) + 1,
    }),
  );

  const isSaveKey = (event: KeyboardEvent) =>
    event.key === "Enter" &&
    (event.ctrlKey || event.metaKey) &&
    !isComposing(event);

  function add(): void {
    if (target !== undefined && book.add(target)) draftField?.focus();
  }

  function onDraftKey(event: KeyboardEvent): void {
    if (!isSaveKey(event)) return;
    event.preventDefault();
    add();
  }

  async function startEdit(note: ParagraphNote): Promise<void> {
    book.startEdit(note);
    await tick();
    const field = root?.querySelector<HTMLTextAreaElement>("[data-note-edit]");
    field?.focus();
    field?.setSelectionRange(field.value.length, field.value.length);
  }

  // Sửa xong thì focus về nút ⋯ của ghi chú đó, nơi đã mở lệnh Sửa.
  async function leaveEdit(noteId: string): Promise<void> {
    await tick();
    root?.querySelector<HTMLElement>(`[data-note="${noteId}"] button`)?.focus();
  }

  function save(noteId: string): void {
    if (book.saveEdit()) void leaveEdit(noteId);
  }

  function cancel(noteId: string): void {
    book.cancelEdit();
    void leaveEdit(noteId);
  }

  function onEditKey(event: KeyboardEvent, noteId: string): void {
    if (isSaveKey(event)) {
      event.preventDefault();
      save(noteId);
    } else if (event.key === "Escape" && !isComposing(event)) {
      // Trong cửa sổ lớn, Esc lúc đang sửa chỉ bỏ phần sửa, không đóng cửa sổ.
      event.preventDefault();
      event.stopPropagation();
      cancel(noteId);
    }
  }

  function goTo(paragraphId: string): void {
    const go = () => host?.goTo(paragraphId);
    if (tools) tools.leaveWindow(go);
    else go();
  }

  function menuItems(paragraph: number | undefined) {
    return [
      { id: "edit", label: t("tool_rail.notes.edit"), disabled: readOnly },
      ...(host
        ? [
            {
              id: "go",
              label: t("tool_rail.notes.go_to"),
              disabled: paragraph === undefined,
            },
          ]
        : []),
    ];
  }
</script>

<div class="notes" bind:this={root}>
  <ViewStateNotice state={situation} />
  {#if situation === "loading"}
    <LoadingState />
  {:else}
    {#if !readOnly}
      <div class="form">
        <label for={`${id}-draft`}>{t("tool_rail.notes.new")}</label>
        <textarea
          id={`${id}-draft`}
          rows="2"
          aria-describedby={`${id}-hint`}
          bind:this={draftField}
          bind:value={book.draft}
          onkeydown={onDraftKey}></textarea>
        <div class="actions">
          <span class="hint" id={`${id}-hint`}>{targetLabel}</span>
          <Button
            variant="primary"
            label={t("tool_rail.notes.add")}
            disabled={noteText(book.draft) === undefined}
            onclick={add}
          />
        </div>
      </div>
    {/if}
    {#if placed.length === 0}
      <p class="hint">{t("tool_rail.notes.empty")}</p>
    {:else}
      <ul aria-label={t("tool_rail.notes.title")}>
        {#each placed as { note, paragraph } (note.id)}
          {@const place =
            paragraph === undefined
              ? t("tool_rail.notes.place_gone")
              : t("tool_rail.notes.place", { number: paragraph })}
          <li data-note={note.id}>
            {#if book.editing === note.id && !readOnly}
              <div class="form">
                <label for={`${id}-edit`}>
                  {t("tool_rail.notes.edit_label", { place })}
                </label>
                <textarea
                  id={`${id}-edit`}
                  rows="4"
                  data-note-edit
                  bind:value={book.editText}
                  onkeydown={(event) => onEditKey(event, note.id)}></textarea>
                <div class="actions">
                  <Button
                    label={t("tool_rail.notes.cancel")}
                    onclick={() => cancel(note.id)}
                  />
                  <Button
                    variant="primary"
                    label={t("tool_rail.notes.save")}
                    disabled={noteText(book.editText) === undefined}
                    onclick={() => save(note.id)}
                  />
                </div>
              </div>
            {:else}
              <div class="text">
                <p>{note.text}</p>
                <small>{place}</small>
              </div>
              <MenuButton
                label={t("tool_rail.notes.menu", { place })}
                items={menuItems(paragraph)}
                onselect={(command: string) =>
                  command === "edit"
                    ? void startEdit(note)
                    : goTo(note.paragraphId)}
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

  .text {
    flex: 1;
    min-inline-size: 0;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }
</style>
