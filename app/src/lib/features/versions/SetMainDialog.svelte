<!-- Hộp xem trước «Đặt làm bản chính» (phiếu P-B82; A24 mục 2 `.diff`, A13 §7): ba hàng Đổi, Giữ, Dò lại. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { focusOnOpen } from "./dialog-focus";
  import { versionNumber } from "./labels";

  interface Props {
    open: boolean;
    // Kho không ghi được, kể cả khi đổi lúc hộp đang mở: hộp ở lại, chỉ không gửi được.
    readOnly: boolean;
    docTitle: string;
    version: DocVersionInfo;
    // Số chỗ gắn sẽ dò lại; lõi chưa đếm được thì không có, và hàng «Dò lại» vắng.
    impact?: { readonly notes: number; readonly scenes: number };
    onsubmit: () => void;
  }

  let {
    open = $bindable(),
    readOnly,
    docTitle,
    version,
    impact,
    onsubmit,
  }: Props = $props();

  const name = $derived(versionNumber(version));
  const rows = $derived([
    {
      kind: "change",
      text: t("versions.main.change_text", { version: name }),
    },
    { kind: "keep", text: t("versions.main.keep_text") },
    ...(impact
      ? [
          {
            kind: "relink",
            text: t("versions.main.relink_text", { ...impact }),
          },
        ]
      : []),
  ]);

  let confirm = $state<HTMLElement>();
  $effect(() => (open ? focusOnOpen(() => confirm) : undefined));

  function submit(): void {
    if (!open || readOnly) return;
    open = false;
    onsubmit();
  }
</script>

<Dialog bind:open title={t("versions.main.title", { version: name })}>
  <p>{docTitle}</p>
  <dl>
    {#each rows as { kind, text } (kind)}
      <div>
        <dt class={kind}>{t(`versions.main.${kind}`)}</dt>
        <dd>{text}</dd>
      </div>
    {/each}
  </dl>
  {#snippet footer()}
    <Button label={t("versions.main.cancel")} onclick={() => (open = false)} />
    <span bind:this={confirm}>
      <Button
        variant="primary"
        label={t("versions.main.submit")}
        disabled={readOnly}
        onclick={submit}
      />
    </span>
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  dl {
    margin: var(--space-2) 0 0;
  }

  dl div {
    display: flex;
    gap: var(--space-3);
    padding-block: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  dl div:last-child {
    border-block-end: 0;
  }

  /* A24 `.pk`: nhãn 52 px. */
  dt {
    flex: none;
    inline-size: calc(var(--space-7) + var(--space-1));
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
  }

  .change {
    color: var(--color-warm);
  }

  .keep {
    color: var(--color-text-muted);
  }

  .relink {
    color: var(--color-accent);
  }

  dd {
    flex: 1;
    min-inline-size: 0;
    margin: 0;
  }
</style>
