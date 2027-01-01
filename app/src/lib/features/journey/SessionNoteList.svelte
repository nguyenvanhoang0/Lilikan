<!-- Ghi chú dưới một hàng phiên: thêm, sửa, xóa có Hoàn tác (phiếu P-F49, ca 8). -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import type { JourNote } from "../../types/gen/JourNote";
  import NoteForm from "./NoteForm.svelte";
  import type { SessionNotes } from "./session-notes.svelte";
  import type { WriteProblem } from "./write-problem";

  interface Props {
    book: SessionNotes;
    session_id: string;
    // Giờ của phiên, để nút cùng tên ở các hàng đọc ra khác nhau.
    time: string;
    // Lý do không ghi được.
    locked?: string;
  }

  let { book, session_id, time, locked }: Props = $props();

  let root: HTMLDivElement;
  // `save` giữ nguyên qua các lần thử lại của một ô, để gửi lại đúng lượt đã gửi.
  let form = $state.raw<{
    note?: JourNote;
    save: (body: string) => Promise<WriteProblem | null>;
  }>();
  let removing = $state<number>();
  let problem = $state.raw<{ note: JourNote; found: WriteProblem }>();
  const notes = $derived(book.of(session_id));

  // Nút vừa bấm biến mất cùng ô hay cùng ghi chú.
  async function refocus(note_no?: number): Promise<void> {
    await tick();
    const page = root?.ownerDocument;
    if (!page || page.activeElement !== page.body) return;
    const target =
      (note_no === undefined
        ? null
        : root.querySelector<HTMLElement>(`[data-note="${note_no}"] button`)) ??
      root.querySelector<HTMLElement>("[data-add]");
    target?.focus();
  }

  function open(note?: JourNote): void {
    if (locked || removing !== undefined) return;
    problem = undefined;
    form = {
      note,
      save: note
        ? (body) => book.edit(session_id, note, body)
        : book.adder(session_id),
    };
  }

  function close(unsure: boolean): void {
    const note_no = form?.note?.note_no;
    form = undefined;
    // Bỏ lúc chưa biết đã ghi hay chưa thì đọc lại để thấy đúng cái đang có.
    if (unsure) void book.load(session_id);
    void refocus(note_no);
  }

  async function remove(note: JourNote): Promise<void> {
    if (locked || removing !== undefined) return;
    removing = note.note_no;
    const found = await book.remove(session_id, note);
    removing = undefined;
    problem = found === null ? undefined : { note, found };
    await refocus(note.note_no);
  }

  function drop(): void {
    const note_no = problem?.note.note_no;
    problem = undefined;
    void book.load(session_id).then(() => refocus(note_no));
  }
</script>

<div class="notes" bind:this={root}>
  {#each notes as note (note.note_no)}
    <div data-note={note.note_no}>
      {#if form?.note?.note_no === note.note_no}
        <NoteForm
          initial={note.body}
          locked={!!locked}
          onsave={form.save}
          onclose={close}
        />
      {:else}
        <div class="note">
          <small>{note.body}</small>
          <button
            type="button"
            aria-label={t("journey.notes.edit_named", { note: note.body })}
            aria-disabled={!!locked || undefined}
            title={locked}
            onclick={() => open(note)}
          >
            {t("journey.notes.edit")}
          </button>
          <button
            type="button"
            aria-label={t("journey.notes.delete_named", { note: note.body })}
            aria-disabled={!!locked || undefined}
            title={locked}
            onclick={() => void remove(note)}
          >
            {t("journey.notes.delete")}
          </button>
        </div>
      {/if}
      {#if problem?.note.note_no === note.note_no}
        <div class="problem">
          <span role="alert">{problem.found.message}</span>
          <Button
            label={t("journey.retry")}
            onclick={() => void remove(note)}
          />
          <Button label={t("journey.drop")} onclick={drop} />
        </div>
      {/if}
    </div>
  {/each}
  {#if book.failed(session_id)}
    <div class="problem">
      <span role="alert">{t("journey.notes.failure")}</span>
      <Button
        label={t("journey.retry")}
        onclick={() => void book.load(session_id).then(() => refocus())}
      />
    </div>
  {/if}
  {#if form && !form.note}
    <NoteForm locked={!!locked} onsave={form.save} onclose={close} />
  {:else}
    <button
      type="button"
      data-add
      aria-label={t("journey.notes.add_named", { time })}
      aria-disabled={!!locked || undefined}
      title={locked}
      onclick={() => open()}
    >
      {t("journey.notes.add")}
    </button>
  {/if}
</div>

<style>
  .notes {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    inline-size: 100%;
  }

  [data-note] {
    inline-size: 100%;
  }

  .note,
  .problem {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 var(--space-3);
  }

  .problem {
    gap: var(--space-2);
    padding-block: var(--space-1);
    color: var(--color-error);
  }

  small,
  .problem {
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  small {
    min-inline-size: 0;
    color: var(--color-text);
    overflow-wrap: anywhere;
  }

  button {
    min-block-size: var(--space-5);
    min-inline-size: var(--space-5);
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  button[aria-disabled] {
    color: var(--color-text-muted);
    cursor: default;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
