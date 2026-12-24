<!-- Hộp «Cảnh mới từ vùng chọn» (phiếu P-B71; A25 mục 2). Loại cảnh lấy theo cảnh trước nên không có ô. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { passageLabel } from "./labels";
  import { hasText, type ChapterItem, type Passage } from "./scenes";

  interface Props {
    open: boolean;
    chapter: ChapterItem;
    passage: Passage;
    timeline: string;
    // Tên lấy sẵn từ vùng chọn.
    name: string;
    oncancel: () => void;
    oncreate: (name: string) => void;
  }

  let {
    open = $bindable(),
    chapter,
    passage,
    timeline,
    name = $bindable(),
    oncancel,
    oncreate,
  }: Props = $props();

  const ready = $derived(hasText(name));

  function submit(event?: Event): void {
    event?.preventDefault();
    if (ready) oncreate(name.trim());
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
  {oncancel}
>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form onsubmit={submit} {onkeydown}>
    <p class="crumb">
      {t("scene_forms.create.chapter", {
        chapter: chapter.chapter_no,
        title: chapter.title,
      })}
    </p>
    <TextField
      label={t("scene_forms.create.name")}
      bind:value={name}
      required
    />
    <dl>
      <dt>{t("scene_forms.create.anchor")}</dt>
      <dd data-scene-anchor>
        {t("scene_forms.anchor", {
          chapter: chapter.chapter_no,
          passage: passageLabel(passage),
        })}
      </dd>
      <dt>{t("scene_forms.create.timeline")}</dt>
      <dd>{timeline}</dd>
    </dl>
  </form>
  {#snippet footer()}
    <Button
      label={t("scene_forms.create.cancel")}
      onclick={() => {
        open = false;
        oncancel();
      }}
    />
    <Button
      label={t("scene_forms.create.confirm")}
      variant="primary"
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
