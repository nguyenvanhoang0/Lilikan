<!-- Hộp «Gắn nơi dùng» (phiếu P-B69; A26 mục 1), mở với đích chọn sẵn. Đích mới gắn là «Tham khảo». -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isAttached, type AttachTarget, type Idea } from "./ideas";

  interface Props {
    open: boolean;
    idea: Idea | undefined;
    targets: readonly AttachTarget[];
    targetId: string;
    // Trả `false` khi kho bận: hộp ở lại.
    onattach: (idea: Idea, target: AttachTarget) => boolean;
  }

  let {
    open = $bindable(),
    idea,
    targets,
    targetId = $bindable(),
    onattach,
  }: Props = $props();

  let busy = $state(false);

  const target = $derived(targets.find((item) => item.id === targetId));
  const exists = $derived(idea !== undefined && isAttached(idea, targetId));
  const options = $derived(
    targets.map(({ id, kind, label }) => ({
      value: id,
      label,
      description: t(`idea_capture.attach.kind.${kind}`),
    })),
  );

  $effect(() => {
    if (open) busy = false;
  });

  function submit(): void {
    if (!idea || !target || exists) return;
    busy = !onattach(idea, target);
    if (!busy) open = false;
  }
</script>

<Dialog bind:open title={t("idea_capture.attach.title")}>
  <div class="body">
    <p class="crumb">
      {t("idea_capture.attach.crumb", { title: idea?.title ?? "" })}
    </p>
    <p>{t("idea_capture.attach.hint")}</p>
    <div>
      <Dropdown
        label={t("idea_capture.attach.target")}
        {options}
        bind:value={targetId}
      />
    </div>
    <p class="note" role="status">
      {#if busy}
        {t("idea_capture.attach.busy")}
      {:else if exists}
        {t("idea_capture.attach.exists")}
      {/if}
    </p>
  </div>
  {#snippet footer()}
    <Button
      label={t("idea_capture.attach.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      variant="primary"
      label={t("idea_capture.attach.submit")}
      disabled={exists}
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

  .crumb,
  .note {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .note:empty {
    display: none;
  }
</style>
