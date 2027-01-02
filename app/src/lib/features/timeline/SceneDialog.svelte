<!-- Hộp thêm cảnh dự kiến và sửa cảnh (phiếu P-B70, P-F14, P-F27): Tên, nơi đặt, Loại, Tóm tắt. Gửi lại đủ cả ba vì lõi ghi đè cả ba. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { TlSceneType } from "../../types/gen/TlSceneType";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { ChoiceOption } from "../../ui/overlay/choice";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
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
    // Tên hộp thêm cảnh khi nơi dùng gọi khác, đã qua t().
    newTitle?: string;
    // Nơi đặt cảnh mới (phiếu P-F27); thiếu thì hộp không có ô «Đặt ở».
    places?: readonly ChoiceOption[];
    place?: string;
    onsave: (fields: SceneFields, place: string) => void;
    // Có thì hộp thêm cảnh có nút «Thêm và tiếp» (phiếu P-F82): trả `true` khi đã thêm, hộp ở lại với ô tên trống.
    onmore?: (fields: SceneFields, place: string) => Promise<boolean>;
  }

  let {
    open = $bindable(),
    scene,
    types,
    busy,
    error,
    newTitle = t("timeline.scene.new_title"),
    places = [],
    place = "",
    onsave,
    onmore,
  }: Props = $props();

  const NO_TYPE = "";

  const id = $props.id();
  let title = $state(untrack(() => scene?.title ?? ""));
  let summary = $state(untrack(() => scene?.summary ?? ""));

  let typeCode = $state(untrack(() => scene?.type_code ?? NO_TYPE));

  let chosenPlace = $state(untrack(() => place));

  askAboutForm({
    open: () => open,
    dirty: () =>
      retyped(title, scene?.title) ||
      retyped(summary, scene?.summary ?? undefined),
    sending: () => busy,
    discard: () => (open = false),
  });

  const typeOptions = $derived([
    { value: NO_TYPE, label: t("timeline.scene.type_none") },
    ...types.map(({ type_code, name }) => ({ value: type_code, label: name })),
    // Loại đã rời danh mục: vẫn giữ được khi chỉ sửa tên.
    ...(scene?.type_code &&
    !types.some(({ type_code }) => type_code === scene.type_code)
      ? [{ value: scene.type_code, label: t("timeline.scene.type_gone") }]
      : []),
  ]);
  const heading = $derived(scene ? t("timeline.scene.edit_title") : newTitle);
  const ready = $derived(!busy && hasText(title));

  let form = $state<HTMLFormElement>();
  const fields = (): SceneFields => ({
    title: title.trim(),
    summary: hasText(summary) ? summary.trim() : null,
    type_code: typeCode === NO_TYPE ? null : typeCode,
  });

  function submit(event?: Event): void {
    event?.preventDefault();
    if (ready) onsave(fields(), chosenPlace);
  }

  // Giữ nơi đứng; chữ và loại là của cảnh vừa thêm.
  async function addAnother(): Promise<void> {
    if (!ready || !(await onmore?.(fields(), chosenPlace))) return;
    title = "";
    summary = "";
    typeCode = NO_TYPE;
    await tick();
    form?.querySelector("input")?.focus();
  }

  // Enter khi đang ghép chữ thuộc bộ gõ, không gửi hộp.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && isComposing(event)) event.preventDefault();
  }
</script>

<Dialog {busy} bind:open title={heading} size="medium">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form bind:this={form} inert={busy} onsubmit={submit} {onkeydown}>
    <TextField label={t("timeline.scene.name")} bind:value={title} required />
    {#if places.length > 0}
      <div>
        <span class="label">{t("timeline.scene.place")}</span>
        <Dropdown
          label={t("timeline.scene.place")}
          variant="field"
          options={places}
          bind:value={chosenPlace}
        />
      </div>
    {/if}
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
    {#if onmore && !scene}
      <Button
        label={t("timeline.scene.create_more")}
        disabled={!ready}
        onclick={() => void addAnother()}
      />
    {/if}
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
