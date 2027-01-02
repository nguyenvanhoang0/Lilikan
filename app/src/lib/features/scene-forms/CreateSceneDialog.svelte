<!-- Hộp «Cảnh mới từ vùng chọn» (phiếu P-B71; A25 mục 2). Loại lấy sẵn theo cảnh trước, đổi được (phiếu
     P-F14). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import type { TlSceneType } from "../../types/gen/TlSceneType";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import { anchorLabel, chapterLabel } from "./labels";
  import { hasText, type ChapterItem, type Passage } from "./scenes";

  interface Props {
    open: boolean;
    chapter: ChapterItem;
    passage: Passage;
    timeline: string;
    // Tên lấy sẵn từ vùng chọn.
    name: string;
    // Loại lấy sẵn; `types` rỗng thì hộp không có ô loại.
    typeCode?: string | null;
    types?: readonly Pick<TlSceneType, "type_code" | "name">[];
    // Đang lưu và tạo: hộp giữ nguyên tới khi có kết quả.
    busy?: boolean;
    // Lỗi của lượt vừa gửi; hộp ở lại để tác giả thử lại.
    error?: unknown;
    oncancel: () => void;
    oncreate: (name: string) => void;
  }

  let {
    open = $bindable(),
    chapter,
    passage,
    timeline,
    name = $bindable(),
    typeCode = $bindable(null),
    types = [],
    busy = false,
    error = null,
    oncancel,
    oncreate,
  }: Props = $props();

  // Tên lấy sẵn lúc mở: chưa sửa thì chưa phải chữ của tác giả.
  let given = $state(untrack(() => name));
  $effect(() => {
    if (open) given = untrack(() => name);
  });

  askAboutForm({
    open: () => open,
    dirty: () => retyped(name, given),
    sending: () => busy,
    discard: () => (open = false),
  });

  const ready = $derived(hasText(name));

  function submit(event?: Event): void {
    event?.preventDefault();
    if (ready && !busy) oncreate(name.trim());
  }

  // Enter khi đang ghép chữ thuộc bộ gõ, không gửi hộp.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && isComposing(event)) event.preventDefault();
  }
</script>

<Dialog
  bind:open
  title={t("scene_forms.create.title")}
  size="medium"
  {busy}
  {oncancel}
>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form onsubmit={submit} {onkeydown}>
    <p class="crumb">
      {chapter.chapter_no === null
        ? chapter.title
        : t("scene_forms.create.chapter", {
            chapter: chapterLabel(chapter),
            title: chapter.title,
          })}
    </p>
    <TextField
      label={t("scene_forms.create.name")}
      bind:value={name}
      required
    />
    {#if types.length > 0}
      <div class="type">
        <span>{t("scene_forms.create.type")}</span>
        <Dropdown
          label={t("scene_forms.create.type")}
          variant="field"
          options={types.map(({ type_code, name: label }) => ({
            value: type_code,
            label,
          }))}
          value={typeCode ?? ""}
          onchange={(value: string) => (typeCode = value)}
          disabled={busy}
        />
      </div>
    {/if}
    <dl>
      <dt>{t("scene_forms.create.anchor")}</dt>
      <dd data-scene-anchor>
        {anchorLabel(chapter, passage)}
      </dd>
      <dt>{t("scene_forms.create.timeline")}</dt>
      <dd>{timeline}</dd>
    </dl>
    {#if error !== null}<ErrorState {error} />{/if}
  </form>
  {#snippet footer()}
    <Button
      label={t("scene_forms.create.cancel")}
      disabled={busy}
      onclick={() => {
        open = false;
        oncancel();
      }}
    />
    <Button
      label={t("scene_forms.create.confirm")}
      variant="primary"
      {busy}
      disabled={!ready}
      onclick={() => submit()}
    />
  {/snippet}
</Dialog>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .type {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .type span {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-secondary);
  }

  .crumb {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* Cột nhãn 110 px của `.frow`, theo thang khoảng cách (72 + 32). */
  dl {
    display: grid;
    grid-template-columns: calc(var(--space-8) + var(--space-6)) minmax(0, 1fr);
    gap: var(--space-2) var(--space-3);
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  dt {
    color: var(--color-text-muted);
  }

  dd {
    margin: 0;
  }
</style>
