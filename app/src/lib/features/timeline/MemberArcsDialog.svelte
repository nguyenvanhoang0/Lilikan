<!-- Hộp «Thuộc Arc…» của một cảnh hay một Chương (phiếu P-F27): đánh dấu nhiều Arc, hoặc gõ tên một Arc mới. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import type { TlArcTarget } from "../../types/gen/TlArcTarget";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { shownName } from "./labels";
  import {
    arcsOfMember,
    hasText,
    sortedArcs,
    type Board,
    type MemberArcs,
  } from "./timeline";

  interface Props {
    open: boolean;
    board: Board;
    target: TlArcTarget;
    // Đã qua t().
    title: string;
    // Đang chờ lõi: hộp ở lại và không gửi thêm.
    busy: boolean;
    // Câu báo của lượt gửi vừa lỗi, đã qua t(); rỗng khi không có.
    error: string;
    onsave: (change: MemberArcs) => void;
  }

  let {
    open = $bindable(),
    board,
    target,
    title,
    busy,
    error,
    onsave,
  }: Props = $props();

  const before = untrack(() => [...arcsOfMember(board, target)]);
  const wanted = new SvelteSet<string>(before);
  let newArc = $state("");
  const arcs = $derived(sortedArcs(board));

  function submit(event?: Event): void {
    event?.preventDefault();
    if (busy) return;
    onsave({
      wanted: [...wanted],
      before,
      title: hasText(newArc) ? newArc.trim() : null,
    });
  }

  function toggle(id: string, on: boolean): void {
    if (on) wanted.add(id);
    else wanted.delete(id);
  }

  // Enter khi đang ghép chữ thuộc bộ gõ, không gửi hộp.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && isComposing(event)) event.preventDefault();
  }
</script>

<Dialog {busy} bind:open {title} size="medium">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form inert={busy} onsubmit={submit} {onkeydown}>
    {#if arcs.length > 0}
      <ul aria-label={t("timeline.scene.arcs_list")} data-scene-arcs>
        {#each arcs as arc (arc.arc_id)}
          <li>
            <Checkbox
              label={shownName(arc.title)}
              checked={wanted.has(arc.arc_id)}
              onchange={(on: boolean) => {
                toggle(arc.arc_id, on);
              }}
            />
          </li>
        {/each}
      </ul>
    {:else}
      <p>{t("timeline.arc.none")}</p>
    {/if}
    <TextField label={t("timeline.arc.new_title")} bind:value={newArc} />
    {#if error}<p class="error" role="alert">{error}</p>{/if}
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
      disabled={busy}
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

  /* Danh sách dài cuộn riêng, ô «Arc mới» và nút Lưu luôn còn trong hộp. */
  ul {
    max-block-size: calc(var(--space-6) * 8);
    margin: 0;
    padding: 0;
    overflow: auto;
    list-style: none;
  }

  li {
    overflow-wrap: anywhere;
  }

  p {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .error {
    color: var(--color-error);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
