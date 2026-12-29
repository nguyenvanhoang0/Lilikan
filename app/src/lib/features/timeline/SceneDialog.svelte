<!-- Hộp thêm và sửa cảnh dự kiến (phiếu P-B70): chỉ Tên và Tóm tắt; loại cảnh gửi lại nguyên vì lõi ghi đè cả ba. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { TlPlannedScene } from "../../types/gen/TlPlannedScene";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { hasText, type SceneFields } from "./timeline";

  interface Props {
    open: boolean;
    // null là cảnh mới.
    scene: TlPlannedScene | null;
    // Đang chờ lõi: hộp ở lại và không gửi thêm.
    busy: boolean;
    // Câu báo của lượt gửi vừa lỗi, đã qua t(); rỗng khi không có.
    error: string;
    onsave: (fields: SceneFields) => void;
  }

  let { open = $bindable(), scene, busy, error, onsave }: Props = $props();

  const id = $props.id();
  let title = $state(untrack(() => scene?.title ?? ""));
  let summary = $state(untrack(() => scene?.summary ?? ""));

  const ready = $derived(!busy && hasText(title));

  function submit(event?: Event): void {
    event?.preventDefault();
    if (!ready) return;
    onsave({
      title: title.trim(),
      summary: hasText(summary) ? summary.trim() : null,
      type_code: scene?.type_code ?? null,
    });
  }

  // Enter khi đang ghép chữ thuộc bộ gõ, không gửi hộp.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && isComposing(event)) event.preventDefault();
  }
</script>

<Dialog
  {busy}
  bind:open
  title={t(scene ? "timeline.scene.edit_title" : "timeline.scene.new_title")}
  size="medium"
>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form inert={busy} onsubmit={submit} {onkeydown}>
    <TextField label={t("timeline.scene.name")} bind:value={title} required />
    <div>
      <label for={`${id}-summary`}>{t("timeline.scene.summary")}</label>
      <textarea id={`${id}-summary`} rows="3" bind:value={summary}></textarea>
    </div>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </form>
  {#snippet footer()}
    <Button
      label={t("timeline.cancel")}
      disabled={busy}
      onclick={() => (open = false)}
    />
    <Button
      label={t(scene ? "timeline.scene.save" : "timeline.scene.create")}
      variant="primary"
      disabled={!ready}
      onclick={() => submit()}
    />
  {/snippet}
</Dialog>

<style>
  form,
  div {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  div {
    gap: var(--space-1);
  }

  label {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-secondary);
  }

  textarea {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-text-muted);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    resize: vertical;
  }

  textarea:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .error {
    margin: 0;
    color: var(--color-error);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
