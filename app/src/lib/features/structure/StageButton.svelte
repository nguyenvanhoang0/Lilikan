<!-- Nhãn Chương: nút riêng trên dòng, chọn là áp (phiếu P-B79; A21 `.stl`). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { iconTip } from "../../ui/overlay/icon-tip.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { MenuItem } from "../../ui/overlay/menu";
  import {
    STAGES,
    currentMark,
    currentStage,
    stageAllowed,
    type Stage,
  } from "./stages";
  import type { StructureChapter } from "./structure";

  interface Props {
    chapter: StructureChapter;
    // Tên Chương để đọc, đã qua t().
    name: string;
    // Nhãn đang ghi, hiện thay nhãn của lõi.
    sending?: Stage | undefined;
    pubEnabled: boolean;
    readOnly: boolean;
    onselect: (stage: Stage) => void;
  }

  let { chapter, name, sending, pubEnabled, readOnly, onselect }: Props =
    $props();

  // Chưa đặt nhãn mà đã đăng thì chỉ nói «Đã đăng», như Tiến độ.
  const stage = $derived(
    sending ??
      (chapter.published && !currentMark(chapter)
        ? "published"
        : currentStage(chapter)),
  );
  const marked = $derived(chapter.published && stage !== "published");
  const text = $derived(t(`structure.stage.${stage}`));
  const label = $derived(
    t("structure.stage.button", { chapter: name, stage: text }),
  );
  // Lý do của các nhãn mờ nằm ở cuối menu, như dòng cuối của A21.
  const reasons = $derived([
    ...(chapter.revisions.length === 0 ? ["need_revision"] : []),
    ...(pubEnabled ? ["need_target"] : []),
  ]);
  const items = $derived<MenuItem[]>([
    ...STAGES.map((item) => ({
      id: item,
      label: t(`structure.stage.${item}`),
      checked: item === stage,
      radio: true,
      disabled: !stageAllowed(chapter, item, pubEnabled),
    })),
    ...reasons.map((reason, index) => ({
      id: reason,
      label: t(`structure.stage.${reason}`),
      disabled: true,
      separatorBefore: index === 0,
    })),
  ]);
</script>

{#snippet dot()}<i class={stage}></i>{/snippet}

<span class="stage">
  {#if readOnly}
    <button type="button" aria-label={label} {@attach iconTip(label)} disabled>
      {@render dot()}{text}
    </button>
  {:else}
    <MenuButton
      {items}
      {label}
      onselect={(id: string) => {
        const picked = STAGES.find((item) => item === id);
        if (picked) onselect(picked);
      }}
    >
      {@render dot()}{text}
    </MenuButton>
  {/if}
  {#if marked}
    <span class="mark">{t("structure.stage.published")}</span>
  {/if}
</span>

<style>
  .stage {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
  }

  /* Cùng hình với dấu ở Tiến độ. */
  .mark {
    padding: var(--focus-ring-width) var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    color: var(--color-accent);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* Cùng cỡ với nút của `MenuButton`, để dòng không đổi khi kho chỉ đọc. */
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    min-inline-size: var(--control-height);
    block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    color: var(--color-text-muted);
    font: inherit;
    font-size: var(--font-size-secondary);
  }

  i {
    box-sizing: border-box;
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border: var(--selected-ring-width) solid var(--color-accent);
    border-radius: var(--radius-pill);
  }

  .planned {
    border-color: var(--color-text-muted);
    border-style: dashed;
  }

  .writing {
    border-color: var(--color-warm);
    background: var(--color-warm);
  }

  .draft_done,
  .edited {
    background: var(--color-accent);
  }

  .published {
    border-color: var(--color-text);
    background: var(--color-text);
  }
</style>
