<!-- Ghi chú của mệnh đề ở trang chi tiết (phiếu P-E42). Lưu lỗi thì chữ còn nguyên, có Thử lại; rời trang khi còn chữ chưa
     lưu thì cổng lưu chung hỏi. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { message } from "../../workspace/idea-writes";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";

  interface Props {
    note: string | null;
    writable: boolean;
    // Vắng thì chỉ đọc.
    onsave?: (note: string) => Promise<void>;
  }

  let { note, writable, onsave }: Props = $props();

  const id = $props.id();
  let root = $state<HTMLElement>();
  let editing = $state(false);
  let initial = $state("");
  let text = $state("");
  let saving = $state(false);
  let failure = $state("");

  askAboutForm({
    open: () => editing && writable,
    dirty: () => retyped(text, initial),
    sending: () => saving,
    discard: () => (editing = false),
  });

  async function start(): Promise<void> {
    initial = note ?? "";
    text = initial;
    failure = "";
    editing = true;
    await tick();
    root?.querySelector("textarea")?.focus();
  }

  async function stop(): Promise<void> {
    editing = false;
    await tick();
    root?.querySelector<HTMLElement>("[data-edit-note] button")?.focus();
  }

  // Ô trống thì Esc đóng ô; còn chữ thì ở lại, và không để Esc đưa con trỏ lên tab (HD-567).
  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || isComposing(event)) return;
    event.preventDefault();
    if (text.trim() === "" && !saving) void stop();
  }

  async function save(): Promise<void> {
    if (saving || !onsave) return;
    if (!retyped(text, initial)) return stop();
    saving = true;
    failure = "";
    try {
      await onsave(text.trim() === "" ? "" : text);
    } catch (cause) {
      failure = message(cause);
      return;
    } finally {
      saving = false;
    }
    await stop();
  }
</script>

<div class="box" data-note bind:this={root}>
  {#if editing}
    <label for={id}>{t("propositions.add.note")}</label>
    <textarea {id} rows="3" readonly={saving} bind:value={text} {onkeydown}
    ></textarea>
    {#if failure}<p class="failure" role="alert">{failure}</p>{/if}
    <div class="line">
      <Button
        label={failure
          ? t("ui.basic.error_state.retry")
          : t("propositions.note.save")}
        variant="primary"
        disabled={!writable}
        busy={saving}
        onclick={() => void save()}
      />
      <Button
        label={t("propositions.note.cancel")}
        disabled={saving}
        onclick={() => void stop()}
      />
    </div>
  {:else}
    {#if note}<p class="note">{note}</p>{/if}
    {#if onsave}
      <span data-edit-note>
        <Button
          label={t(`propositions.note.${note ? "edit" : "add"}`)}
          disabled={!writable}
          onclick={() => void start()}
        />
      </span>
    {/if}
  {/if}
</div>

<style>
  .box {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .line {
    display: flex;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .note {
    white-space: pre-line;
  }

  .failure {
    color: var(--color-error-text);
  }

  textarea {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    resize: vertical;
  }

  textarea:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
