<!-- Nhãn Chương: nút riêng trên dòng, chọn là áp (phiếu P-B79; A21 `.stl`). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { MenuItem } from "../../ui/overlay/menu";
  import { STAGES, currentStage, stageAllowed, type Stage } from "./stages";
  import type { StructureChapter } from "./structure";

  interface Props {
    chapter: StructureChapter;
    // Tên Chương để đọc, đã qua t().
    name: string;
    pubEnabled: boolean;
    readOnly: boolean;
    onselect: (stage: Stage) => void;
  }

  let { chapter, name, pubEnabled, readOnly, onselect }: Props = $props();

  const stage = $derived(currentStage(chapter));
  const text = $derived(t(`structure.stage.${stage}`));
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

{#if readOnly}
  <Button label={text} icon={dot} disabled />
{:else}
  <MenuButton
    {items}
    label={t("structure.stage.button", { chapter: name, stage: text })}
    onselect={(id: string) => {
      const picked = STAGES.find((item) => item === id);
      if (picked) onselect(picked);
    }}
  >
    {@render dot()}{text}
  </MenuButton>
{/if}

<style>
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
