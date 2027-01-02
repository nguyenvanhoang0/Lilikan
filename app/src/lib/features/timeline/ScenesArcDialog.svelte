<!-- Hộp «Thuộc Arc…» của nhiều cảnh (phiếu P-F82): thêm mọi cảnh đang chọn vào một Arc có sẵn hoặc Arc mới. Arc khác
     của từng cảnh giữ nguyên. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { TlArc } from "../../types/gen/TlArc";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { shownName } from "./labels";
  import { hasText } from "./timeline";

  interface Props {
    open: boolean;
    // Số cảnh đang chọn.
    count: number;
    arcs: readonly TlArc[];
    busy: boolean;
    // Câu báo của lượt gửi vừa lỗi, đã qua t(); rỗng khi không có.
    error: string;
    // `arc` null là tạo Arc mang tên `title`.
    onsave: (arc: TlArc | null, title: string) => void;
  }

  let {
    open = $bindable(),
    count,
    arcs,
    busy,
    error,
    onsave,
  }: Props = $props();

  const NEW = "";
  let chosen = $state(untrack(() => arcs[0]?.arc_id ?? NEW));
  let title = $state("");

  const arc = $derived(arcs.find(({ arc_id }) => arc_id === chosen) ?? null);
  const options = $derived([
    ...arcs.map(({ arc_id, title }) => ({
      value: arc_id,
      label: shownName(title),
    })),
    { value: NEW, label: t("timeline.arc.new_title") },
  ]);
  const ready = $derived(!busy && (arc !== null || hasText(title)));

  function submit(event?: Event): void {
    event?.preventDefault();
    if (ready) onsave(arc, arc ? arc.title : title.trim());
  }

  // Enter khi đang ghép chữ thuộc bộ gõ, không gửi hộp.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && isComposing(event)) event.preventDefault();
  }
</script>

<Dialog
  {busy}
  bind:open
  title={t("timeline.select.arcs_title", { count })}
  size="medium"
>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form inert={busy} onsubmit={submit} {onkeydown}>
    {#if arcs.length > 0}
      <div>
        <span>{t("timeline.arc.title")}</span>
        <Dropdown
          label={t("timeline.arc.title")}
          variant="field"
          {options}
          bind:value={chosen}
        />
      </div>
    {/if}
    {#if arc === null}
      <TextField label={t("timeline.arc.name")} bind:value={title} required />
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
  </form>
  {#snippet footer()}
    <Button
      label={t("timeline.cancel")}
      disabled={busy}
      onclick={() => (open = false)}
    />
    <Button
      label={t("timeline.scene.arcs_save")}
      variant="primary"
      disabled={!ready}
      onclick={() => submit()}
    />
  {/snippet}
</Dialog>

<style>
  form,
  div {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  div {
    gap: var(--space-1);
  }

  span {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-secondary);
  }

  p {
    margin: 0;
    color: var(--color-error);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
