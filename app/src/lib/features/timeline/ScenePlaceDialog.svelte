<!-- Hộp «Chuyển tới…» (phiếu P-F27, P-F82): đưa một hay nhiều cảnh dự kiến tới đầu, cuối, hoặc ngay sau một cảnh của
     một Quyển hay Chưa phân bổ. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { ChoiceOption } from "../../ui/overlay/choice";
  import type { SceneSpot } from "./timeline";

  type Side = "start" | "end" | "after";

  interface Props {
    open: boolean;
    // Đã qua t().
    title: string;
    // Mọi nơi, kể cả nơi đang đứng; có một nơi thì không phải chọn.
    places: readonly ChoiceOption[];
    // Nơi chọn sẵn.
    place: string;
    // Các cảnh khác ở một nơi, cho «Sau cảnh…».
    othersAt: (place: string) => readonly ChoiceOption[];
    onmove: (place: string, spot: SceneSpot) => void;
  }

  let {
    open = $bindable(),
    title,
    places,
    place: first,
    othersAt,
    onmove,
  }: Props = $props();

  let place = $state(untrack(() => first));
  let chosenSide = $state<Side>("end");
  let chosenAfter = $state("");
  let afterBox = $state<HTMLElement>();
  let pointing = false;

  const others = $derived(othersAt(place));
  // Đổi sang nơi không có cảnh nào thì không đứng sau cảnh nào được.
  const side = $derived(
    chosenSide === "after" && others.length === 0 ? "end" : chosenSide,
  );
  const after = $derived(
    others.some(({ value }) => value === chosenAfter) ? chosenAfter : "",
  );

  // Bấm chuột thì mở luôn danh sách cảnh, bớt một lần bấm; đi bằng mũi tên thì không giành focus.
  async function choose(value: Side): Promise<void> {
    chosenSide = value;
    if (value !== "after" || !pointing) return;
    await tick();
    const list = afterBox?.querySelector("button");
    // Cú bấm bằng mã không đưa focus tới nút, mà phím của danh sách nghe ở nút.
    list?.focus();
    list?.click();
  }

  function confirm(): void {
    open = false;
    onmove(place, side === "after" ? { after } : side);
  }
</script>

<Dialog bind:open {title} size="medium">
  {#if places.length > 1}
    <div class="field">
      <span>{t("timeline.scene.place")}</span>
      <Dropdown
        label={t("timeline.scene.place")}
        variant="field"
        options={places}
        bind:value={place}
      />
    </div>
  {/if}
  <div
    class="field side"
    role="presentation"
    onpointerdowncapture={() => (pointing = true)}
    onkeydowncapture={() => (pointing = false)}
  >
    <span>{t("timeline.scene.move_side")}</span>
    <SegmentedControl
      label={t("timeline.scene.move_side")}
      options={[
        { value: "start", label: t("timeline.scene.move_start") },
        { value: "end", label: t("timeline.scene.move_end") },
        {
          value: "after",
          label: t("timeline.scene.move_after"),
          disabled: others.length === 0,
        },
      ]}
      value={side}
      onchange={(value: Side) => void choose(value)}
    />
  </div>
  {#if side === "after"}
    <div class="field" bind:this={afterBox}>
      <span>{t("timeline.scene.move_after_which")}</span>
      <Dropdown
        label={t("timeline.scene.move_after_which")}
        variant="field"
        options={others}
        value={after}
        onchange={(value: string) => (chosenAfter = value)}
      />
    </div>
  {/if}
  {#snippet footer()}
    <Button label={t("timeline.cancel")} onclick={() => (open = false)} />
    <Button
      label={t("timeline.scene.move_confirm")}
      variant="primary"
      disabled={side === "after" && after === ""}
      onclick={confirm}
    />
  {/snippet}
</Dialog>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .field + .field {
    margin-block-start: var(--space-3);
  }

  .side {
    align-items: flex-start;
  }

  span {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-secondary);
  }
</style>
