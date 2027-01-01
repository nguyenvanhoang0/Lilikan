<!-- Hộp «Lưu phiên bản» (phiếu P-B82; A24 mục 2, A3 F12). Tên không bắt buộc nên Enter hay nút Lưu luôn gửi được. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { versionName } from "./labels";

  interface Props {
    open: boolean;
    // Kho không ghi được, kể cả khi đổi lúc hộp đang mở: hộp ở lại, chỉ không gửi được.
    readOnly: boolean;
    docTitle: string;
    // Bản được chép sang bản mới, và nó có phải bản đang viết không.
    source: DocVersionInfo;
    sourceWorking: boolean;
    oncreate: (label: string | null) => void;
  }

  let {
    open = $bindable(),
    readOnly,
    docTitle,
    source,
    sourceWorking,
    oncreate,
  }: Props = $props();

  let name = $state("");
  let form = $state<HTMLElement>();

  // Mỗi lần mở là một tên mới, và con trỏ vào thẳng ô tên thay vì nút đóng của hộp.
  $effect(() => {
    if (!open) return;
    name = "";
    const frame = globalThis.requestAnimationFrame(() =>
      form?.querySelector("input")?.focus(),
    );
    return () => globalThis.cancelAnimationFrame(frame);
  });

  askAboutForm({
    open: () => open && !readOnly,
    dirty: () => retyped(name),
    discard: () => (open = false),
  });

  function submit(): void {
    if (!open || readOnly) return;
    open = false;
    oncreate(name.trim() || null);
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    submit();
  }
</script>

<Dialog bind:open title={t("versions.create.title")}>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="content" bind:this={form} {onkeydown}>
    <p class="crumb">{docTitle}</p>
    <p>
      {t(sourceWorking ? "versions.create.source" : "versions.create.shown", {
        version: versionName(source),
      })}
    </p>
    <TextField label={t("versions.create.name")} bind:value={name} />
  </div>
  {#snippet footer()}
    <Button
      label={t("versions.create.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      variant="primary"
      label={t("versions.create.submit")}
      disabled={readOnly}
      onclick={submit}
    />
  {/snippet}
</Dialog>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
