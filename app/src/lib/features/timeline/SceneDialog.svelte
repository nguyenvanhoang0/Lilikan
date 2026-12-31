<!-- Hộp thêm cảnh dự kiến và sửa cảnh (phiếu P-B70, P-F14): Tên, Loại, Tóm tắt. Gửi lại đủ cả ba vì lõi ghi đè cả ba. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { TlSceneType } from "../../types/gen/TlSceneType";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { hasText, type SceneFields } from "./timeline";

  interface Props {
    open: boolean;
    // null là cảnh mới.
    scene: SceneFields | null;
    // Danh mục loại của Timeline; rỗng khi Truyện chưa có Timeline, lúc đó chưa có gì để chọn.
    types: readonly Pick<TlSceneType, "type_code" | "name">[];
    // Đang chờ lõi: hộp ở lại và không gửi thêm.
    busy: boolean;
    // Câu báo của lượt gửi vừa lỗi, đã qua t(); rỗng khi không có.
    error: string;
    onsave: (fields: SceneFields) => void;
  }

  let {
    open = $bindable(),
    scene,
    types,
    busy,
    error,
    onsave,
  }: Props = $props();

  const NO_TYPE = "";

  const id = $props.id();
  let title = $state(untrack(() => scene?.title ?? ""));
  let summary = $state(untrack(() => scene?.summary ?? ""));

  let typeCode = $state(untrack(() => scene?.type_code ?? NO_TYPE));

  const typeOptions = $derived([
    { value: NO_TYPE, label: t("timeline.scene.type_none") },
    ...types.map(({ type_code, name }) => ({ value: type_code, label: name })),
    // Loại đã rời danh mục: vẫn giữ được khi chỉ sửa tên.
    ...(scene?.type_code &&
    !types.some(({ type_code }) => type_code === scene.type_code)
      ? [{ value: scene.type_code, label: t("timeline.scene.type_gone") }]
      : []),
  ]);
  const ready = $derived(!busy && hasText(title));

  function submit(event?: Event): void {
    event?.preventDefault();
    if (!ready) return;
    onsave({
      title: title.trim(),
      summary: hasText(summary) ? summary.trim() : null,
      type_code: typeCode === NO_TYPE ? null : typeCode,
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
    {#if types.length > 0}
      <div>
        <span class="label">{t("timeline.scene.type")}</span>
        <Dropdown
          label={t("timeline.scene.type")}
          variant="field"
          options={typeOptions}
          bind:value={typeCode}
        />
      </div>
    {/if}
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

  label,
  .label {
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
