<!-- Hai nhóm trường ở hộp Gộp: «Bổ sung» chỉ đọc, «Khác nhau» phải chọn (phiếu P-K22, F7 mục 3).
     Danh sách đến từ `wiki_merge_preview`; hộp không tự so. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { WikiMergeConflict } from "../../types/gen/WikiMergeConflict";
  import Button from "../../ui/basic/Button.svelte";
  import {
    contentText,
    fieldKey,
    fieldLabel,
    openConflicts,
    pickOf,
    withPick,
    type FieldPicks,
    type MergeLook,
  } from "./merge";
  import MergeValue from "./MergeValue.svelte";

  interface Props {
    look: MergeLook;
    picks: FieldPicks;
  }

  let { look, picks = $bindable() }: Props = $props();
  const uid = $props.id();
  let list = $state<HTMLElement>();

  const added = $derived(look.preview.added);
  const conflicts = $derived(look.preview.conflicts);

  const labelOf = (item: Parameters<typeof fieldLabel>[0]): string => {
    const { name, section } = fieldLabel(item);
    return section
      ? t("wiki_browse.merge.fields.in_section", { name, section })
      : name;
  };

  // Bên giữ lại đứng trước, như câu «Giữ …» ở trên.
  const sidesOf = (conflict: WikiMergeConflict) => [
    { profile: look.kept, content: conflict.destination },
    { profile: look.source, content: conflict.source },
  ];

  function takeAll(id: string): void {
    let next = picks;
    for (const conflict of conflicts) next = withPick(next, look, conflict, id);
    picks = next;
  }

  // Trường đầu tiên chưa chọn, kể cả khi đang cuộn khuất.
  export function focusOpen(): void {
    const [first] = openConflicts(picks, look);
    if (!first) return;
    const index = conflicts.indexOf(first);
    const input = list?.children[index]?.querySelector("input");
    input?.focus({ preventScroll: true });
    list?.children[index]?.scrollIntoView({ block: "nearest" });
  }
</script>

{#if added.length > 0}
  <section aria-labelledby={`${uid}-added`}>
    <h3 id={`${uid}-added`}>
      {t("wiki_browse.merge.fields.added", { kept: look.kept.title })}
    </h3>
    <dl class="added">
      {#each added as item (fieldKey(item.field))}
        <div>
          <dt>{labelOf(item)}</dt>
          <dd>
            <MergeValue
              text={contentText(item.content)}
              field={labelOf(item)}
              name={look.source.title}
            />
          </dd>
        </div>
      {/each}
    </dl>
  </section>
{/if}
{#if conflicts.length > 0}
  <section aria-labelledby={`${uid}-conflicts`}>
    <div class="head">
      <h3 id={`${uid}-conflicts`}>
        {t("wiki_browse.merge.fields.conflicts")}
      </h3>
      {#if conflicts.length > 1}
        <div class="all">
          {#each [look.kept, look.source] as { id, title } (id)}
            <Button
              label={t("wiki_browse.merge.fields.take_all", { name: title })}
              onclick={() => takeAll(id)}
            />
          {/each}
        </div>
      {/if}
    </div>
    <div class="conflicts" bind:this={list}>
      {#each conflicts as conflict (fieldKey(conflict.field))}
        {@const key = fieldKey(conflict.field)}
        {@const label = labelOf(conflict)}
        {@const pick = pickOf(picks, look, conflict)}
        {@const choose = (id: string) =>
          (picks = withPick(picks, look, conflict, id))}
        <div role="radiogroup" aria-label={label} class="conflict">
          <strong>{label}</strong>
          {#each sidesOf(conflict) as { profile, content } (profile.id)}
            <div class="option" class:selected={pick === profile.id}>
              <label>
                <input
                  type="radio"
                  name={`${uid}-${key}`}
                  checked={pick === profile.id}
                  onchange={() => choose(profile.id)}
                />
                <small>{profile.title}</small>
              </label>
              <MergeValue
                text={contentText(content)}
                field={label}
                name={profile.title}
              />
            </div>
          {/each}
          {#if conflict.can_keep_both}
            <div class="option" class:selected={pick === "both"}>
              <label>
                <input
                  type="radio"
                  name={`${uid}-${key}`}
                  checked={pick === "both"}
                  onchange={() => choose("both")}
                />
                {t("wiki_browse.merge.fields.both")}
              </label>
              <small>
                {t("wiki_browse.merge.fields.both_note", {
                  name: look.source.title,
                  field: fieldLabel(conflict).name,
                })}
              </small>
            </div>
          {/if}
        </div>
      {/each}
    </div>
  </section>
{/if}

<style>
  section,
  .conflict,
  .option {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  h3 {
    margin: 0;
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
    overflow-wrap: anywhere;
  }

  .head,
  .all {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  /* Cuộn riêng để phần chỗ dùng và nút Gộp không bị đẩy đi xa. */
  .added,
  .conflicts {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-block-size: calc(var(--space-8) * 7);
    margin: 0;
    padding: var(--space-1);
    overflow: auto;
  }

  .added div {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    gap: var(--space-2);
  }

  dt,
  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  dd {
    min-inline-size: 0;
    margin: 0;
  }

  strong {
    font-weight: var(--font-weight-strong);
    overflow-wrap: anywhere;
  }

  .option {
    gap: var(--space-1);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
  }

  .selected {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--space-5);
    cursor: pointer;
  }

  input {
    flex: none;
    margin: 0;
    accent-color: var(--color-accent);
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }
</style>
