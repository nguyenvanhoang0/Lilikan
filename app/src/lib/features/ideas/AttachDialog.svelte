<!-- Hộp «Gắn nơi dùng» (phiếu P-B68; A26 mục 1). Lõi chỉ nhận Chương, cảnh và bản thảo. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { AttachTarget } from "./ideas";

  interface Props {
    open: boolean;
    title: string;
    targets: readonly AttachTarget[];
    onsubmit: (target: AttachTarget) => void;
  }

  let { open = $bindable(), title, targets, onsubmit }: Props = $props();

  let chosen = $state("");
  const targetId = $derived(chosen || (targets[0]?.id ?? ""));
  const options = $derived(
    targets.map(({ id, kind, label }) => ({
      value: id,
      label,
      description: t(`ideas.attach.kind.${kind}`),
    })),
  );

  $effect(() => {
    if (open) chosen = "";
  });

  function submit(): void {
    const target = targets.find((item) => item.id === targetId);
    if (!target) return;
    open = false;
    onsubmit(target);
  }
</script>

<Dialog bind:open title={t("ideas.attach.title")}>
  <div class="body">
    <p class="crumb">{t("ideas.attach.crumb", { title })}</p>
    <p>{t("ideas.attach.hint")}</p>
    <div>
      <Dropdown
        label={t("ideas.attach.target")}
        {options}
        value={targetId}
        onchange={(value: string) => (chosen = value)}
      />
    </div>
  </div>
  {#snippet footer()}
    <Button label={t("ideas.attach.cancel")} onclick={() => (open = false)} />
    <Button
      variant="primary"
      label={t("ideas.attach.submit")}
      disabled={!targetId}
      onclick={submit}
    />
  {/snippet}
</Dialog>

<style>
  .body {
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
