<!-- Hộp «Chuyển tới…» (phiếu P-F27): đưa cảnh dự kiến sang cuối một Quyển khác hoặc Chưa phân bổ. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { ChoiceOption } from "../../ui/overlay/choice";

  interface Props {
    open: boolean;
    // Tên cảnh, đã thay tên trống.
    name: string;
    // Các nơi khác nơi đang đứng; luôn có ít nhất một.
    places: readonly ChoiceOption[];
    onmove: (place: string) => void;
  }

  let { open = $bindable(), name, places, onmove }: Props = $props();

  let place = $state(untrack(() => places[0]?.value ?? ""));
</script>

<Dialog
  bind:open
  title={t("timeline.scene.move_title", { name })}
  size="medium"
>
  <div>
    <span>{t("timeline.scene.place")}</span>
    <Dropdown
      label={t("timeline.scene.place")}
      variant="field"
      options={places}
      bind:value={place}
    />
    <p>{t("timeline.scene.move_note")}</p>
  </div>
  {#snippet footer()}
    <Button label={t("timeline.cancel")} onclick={() => (open = false)} />
    <Button
      label={t("timeline.scene.move_confirm")}
      variant="primary"
      onclick={() => {
        open = false;
        onmove(place);
      }}
    />
  {/snippet}
</Dialog>

<style>
  div {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  span {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-secondary);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
