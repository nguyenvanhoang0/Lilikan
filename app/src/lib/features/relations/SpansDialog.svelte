<!-- Hộp sửa khoảng của một quan hệ đã có (phiếu P-E37). Phiếu P-E38 nối `rel_spans_set`. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { boundName, momentOptions, sentence } from "./labels";
  import {
    ALWAYS,
    boundFromKey,
    boundKey,
    isReversed,
    openBound,
    pointRange,
    type Bound,
    type Relation,
    type RelationBoard,
    type Span,
  } from "./relations";

  interface Props {
    open: boolean;
    board: RelationBoard;
    relation: Relation;
    onsave: (spans: readonly Span[]) => void;
  }

  let { open = $bindable(), board, relation, onsave }: Props = $props();

  // Quan hệ luôn có thì cho nhập khoảng đầu tiên; để «Từ» trống là vẫn luôn có.
  const EMPTY = {
    id: "new",
    from: ALWAYS,
    to: "ongoing",
  };

  let lines = $state(
    untrack(() =>
      relation.spans.length > 0
        ? relation.spans.map(({ id, start, end }) => ({
            id,
            from: boundKey(start),
            to: boundKey(end),
          }))
        : [{ ...EMPTY }],
    ),
  );
  let tried = $state(false);

  const always = $derived(relation.spans.length === 0);
  const moments = $derived(momentOptions(board));

  // Mốc không còn trong Truyện vẫn phải giữ được khi chỉ sửa đầu kia.
  function lost(bound: Bound | undefined) {
    return bound?.mode !== undefined &&
      ["chapter", "scene"].includes(bound.mode) &&
      !pointRange(board.chapters, bound)
      ? [{ value: boundKey(bound), label: boundName(board, bound) }]
      : [];
  }

  function boundOf(key: string, kept: Bound | undefined): Bound {
    return kept && boundKey(kept) === key ? kept : boundFromKey(board, key);
  }

  const spans = $derived(
    lines
      .filter(({ from }) => from !== ALWAYS)
      .map(({ id, from, to }, index) => ({
        id,
        start: boundOf(from, relation.spans[index]?.start),
        end: boundOf(to, relation.spans[index]?.end),
      })),
  );
  const reversed = $derived(
    spans.some(({ start, end }) => isReversed(board.chapters, start, end)),
  );

  function submit(): void {
    tried = true;
    if (!reversed) onsave(spans);
  }
</script>

<Dialog
  bind:open
  size="medium"
  title={t("relations.edit.title", { relation: sentence(board, relation) })}
>
  <div class="lines">
    {#each lines as line, index (line.id)}
      <div class="line">
        <Dropdown
          label={t("relations.span.from")}
          options={[
            ...(always
              ? [{ value: ALWAYS, label: t("relations.add.from_empty") }]
              : []),
            ...lost(relation.spans[index]?.start),
            {
              value: "unknown",
              label: boundName(board, openBound("unknown")),
            },
            ...moments,
          ]}
          bind:value={line.from}
        />
        <Dropdown
          label={t("relations.span.to")}
          options={[
            ...lost(relation.spans[index]?.end),
            {
              value: "ongoing",
              label: boundName(board, openBound("ongoing")),
            },
            {
              value: "unknown",
              label: boundName(board, openBound("unknown")),
            },
            ...moments,
          ]}
          bind:value={line.to}
          disabled={line.from === ALWAYS}
        />
      </div>
    {/each}
    {#if reversed}
      <p class="error" role={tried ? "alert" : undefined}>
        {t("relations.edit.reversed")}
      </p>
    {/if}
    <p class="hint">{t("relations.edit.hint")}</p>
  </div>
  {#snippet footer()}
    <Button
      label={t("relations.dialog.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      label={t("relations.edit.save")}
      variant="primary"
      onclick={submit}
    />
  {/snippet}
</Dialog>

<style>
  .lines {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }

  p {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .hint {
    color: var(--color-text-muted);
  }

  .error {
    color: var(--color-error);
  }
</style>
