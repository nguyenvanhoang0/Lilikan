<!-- Hộp «Tạo phiên bản» (phiếu P-B82, P-F46; A24 mục 2, A3 F12). Hai tên đều không bắt buộc nên Enter hay nút Tạo luôn gửi
     được. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { versionLabel, versionName, versionNumber } from "./labels";

  interface Props {
    open: boolean;
    // Kho không ghi được, kể cả khi đổi lúc hộp đang mở: hộp ở lại, chỉ không gửi được.
    readOnly: boolean;
    docTitle: string;
    // Bản được chép sang bản mới, và nó có phải bản đang viết không.
    source: DocVersionInfo;
    sourceWorking: boolean;
    // Tên của mốc đang đọc, khi chép một mốc chứ không phải bản mới nhất của `source`.
    markName?: string;
    // Số của phiên bản sắp tạo.
    nextNumber: number;
    // `kept`: tên mới của bản được chép; không có khi tên giữ nguyên.
    oncreate: (label: string | null, kept?: string | null) => void;
  }

  let {
    open = $bindable(),
    readOnly,
    docTitle,
    source,
    sourceWorking,
    markName,
    nextNumber,
    oncreate,
  }: Props = $props();

  let name = $state("");
  let keptName = $state("");
  const next = $derived(t("versions.panel.version", { number: nextNumber }));
  const kept = $derived(versionNumber(source));
  let form = $state<HTMLElement>();

  // Mỗi lần mở là một tên mới, và con trỏ vào thẳng ô tên thay vì nút đóng của hộp.
  $effect(() => {
    if (!open) return;
    name = "";
    keptName = untrack(() => versionLabel(source));
    const frame = globalThis.requestAnimationFrame(() =>
      form?.querySelector("input")?.focus(),
    );
    return () => globalThis.cancelAnimationFrame(frame);
  });

  askAboutForm({
    open: () => open && !readOnly,
    dirty: () => retyped(name) || retyped(keptName, versionLabel(source)),
    discard: () => (open = false),
  });

  function submit(): void {
    if (!open || readOnly) return;
    open = false;
    const label = keptName.trim();
    if (label === versionLabel(source)) oncreate(name.trim() || null);
    else oncreate(name.trim() || null, label || null);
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
    {#if markName !== undefined}
      <p>{t("versions.create.from", { name: markName })}</p>
    {:else if !sourceWorking}
      <p>{t("versions.create.shown", { version: versionName(source) })}</p>
    {/if}
    <p>{t("versions.create.effect", { kept, next })}</p>
    <TextField label={t("versions.create.name", { next })} bind:value={name} />
    <TextField
      label={t("versions.create.kept_name", { kept })}
      bind:value={keptName}
    />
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
