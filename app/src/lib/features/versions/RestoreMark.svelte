<!-- Lệnh «Khôi phục…» ở đầu khung của một mốc, và hộp hỏi của nó (phiếu P-E25, P-F69). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { focusOnOpen } from "./dialog-focus";
  import { versionNumber } from "./labels";
  import { liveVersions } from "./live-versions.svelte";

  interface Props {
    target: DocTarget;
    revisionId: string;
  }

  let { target, revisionId }: Props = $props();

  const book = liveVersions();
  let asking = $state(false);
  let cancel = $state<HTMLElement>();

  const written = $derived(book.writesTo(target));
  const restorable = $derived(
    !book.writing && book.canWrite(target) && !book.gone.has(revisionId),
  );

  // Enter ngay khi hộp vừa mở không được thay bản đang viết.
  $effect(() => (asking ? focusOnOpen(() => cancel) : undefined));

  function restore(): void {
    if (!restorable) return;
    asking = false;
    void book.write(target, { kind: "restore", revisionId });
  }
</script>

<button type="button" disabled={!restorable} onclick={() => (asking = true)}>
  {t("versions.restore.open")}
</button>

<Dialog bind:open={asking} title={t("versions.restore.title")}>
  <p>
    {t("versions.restore.text", {
      version: written ? versionNumber(written) : "",
    })}
  </p>
  {#snippet footer()}
    <span bind:this={cancel}>
      <Button
        label={t("versions.restore.cancel")}
        onclick={() => (asking = false)}
      />
    </span>
    <Button
      variant="primary"
      label={t("versions.restore.submit")}
      disabled={!restorable}
      onclick={restore}
    />
  {/snippet}
</Dialog>
