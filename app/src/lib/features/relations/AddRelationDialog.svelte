<!-- Hộp thêm quan hệ (phiếu P-E37; A18 `.rq-fm`): chọn thẳng loại, rồi đầu kia, chiều khi còn mơ hồ, kiểu và mốc đầu. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Picker from "../../ui/overlay/Picker.svelte";
  import { boundName, momentOptions, sentence, typeName } from "./labels";
  import {
    ALWAYS,
    boundFromKey,
    openBound,
    otherEnds,
    sidesWith,
    typeChoices,
    type DraftIssue,
    type ProfileItem,
    type RelationBoard,
    type RelationDraft,
    type Side,
  } from "./relations";

  interface Props {
    open: boolean;
    board: RelationBoard;
    profile: ProfileItem;
    // Mốc đang xem, điền sẵn cho ô «Từ».
    moment: string;
    oncheck: (draft: RelationDraft) => DraftIssue | null;
    onsave: (draft: RelationDraft) => void;
    onrestoretype: (typeId: string) => void;
  }

  let {
    open = $bindable(),
    board,
    profile,
    moment,
    oncheck,
    onsave,
    onrestoretype,
  }: Props = $props();

  const id = $props.id();
  let form = $state<HTMLFormElement>();
  let choiceValue = $state("");
  let otherId = $state("");
  let side = $state<Side>("out");
  let variant = $state("");
  let from = $state(untrack(() => moment));
  let tried = $state(false);

  const choices = $derived(typeChoices(board, profile));
  const choice = $derived(choices.find(({ value }) => value === choiceValue));
  const ends = $derived(choice ? otherEnds(board, profile, choice) : []);
  const other = $derived(ends.find(({ profile_id }) => profile_id === otherId));
  const sides = $derived(choice && other ? sidesWith(choice, other) : []);
  const asksSide = $derived(choice?.type.directed === true && sides.length > 1);
  const direction = $derived(asksSide || !sides[0] ? side : sides[0]);
  const variants = $derived(choice?.type.variants ?? []);
  const draft = $derived.by((): RelationDraft | null => {
    if (!choice || !other) return null;
    const outward = direction === "out";
    return {
      type_id: choice.type.type_id,
      source_id: outward ? profile.profile_id : other.profile_id,
      target_id: outward ? other.profile_id : profile.profile_id,
      variant: variants.includes(variant) ? variant : (variants[0] ?? null),
      spans:
        from === ALWAYS
          ? []
          : [
              {
                id: "new",
                start: boundFromKey(board, from),
                end: openBound("ongoing"),
              },
            ],
    };
  });
  const issue = $derived(draft && oncheck(draft));
  const starts = $derived([
    { value: ALWAYS, label: t("relations.add.from_empty") },
    ...momentOptions(board),
  ]);
  const removedTypes = $derived(
    [...board.removed_type_ids].flatMap((id) => board.types.get(id) ?? []),
  );

  function profileName(id: string): string {
    return board.profiles.get(id)?.title ?? "";
  }

  async function submit(): Promise<void> {
    tried = true;
    if (draft && !issue) {
      onsave(draft);
      return;
    }
    await tick();
    form
      ?.querySelector("[role='alert']")
      ?.closest("[data-field]")
      ?.querySelector("button")
      ?.focus();
  }

  async function restoreType(typeId: string): Promise<void> {
    onrestoretype(typeId);
    await tick();
    // Nút vừa bấm biến mất, nên đưa focus về ô chọn loại.
    form?.querySelector<HTMLElement>("[data-field='type'] button")?.focus();
  }
</script>

{#snippet alert(message: string)}
  <p class="error" role="alert">{message}</p>
{/snippet}

<Dialog
  bind:open
  size="medium"
  title={t("relations.add.title", { profile: profile.title })}
>
  <form
    {id}
    bind:this={form}
    onsubmit={(event: SubmitEvent) => {
      event.preventDefault();
      void submit();
    }}
  >
    <div data-field="type">
      <Dropdown
        label={t("relations.add.type")}
        options={choices.map(({ value, label }) => ({ value, label }))}
        bind:value={choiceValue}
      />
      {#if tried && !choice}
        {@render alert(t("relations.add.type_missing"))}
      {:else if draft && issue?.field === "type_id"}
        {@render alert(
          t("relations.issue.max_count_exceeded", {
            type: choice?.type.name ?? "",
            relation: sentence(board, draft),
          }),
        )}
      {/if}
    </div>
    {#if removedTypes.length > 0}
      <details>
        <summary>
          {t("relations.add.removed_types", { count: removedTypes.length })}
        </summary>
        <ul>
          {#each removedTypes as type (type.type_id)}
            <li>
              <span>{type.name}</span>
              <Button
                label={t("relations.removed.restore")}
                onclick={() => void restoreType(type.type_id)}
              />
            </li>
          {/each}
        </ul>
      </details>
    {/if}
    {#if choice}
      <div data-field="other">
        <Picker
          label={t("relations.add.other")}
          unit={t("relations.add.other_unit")}
          groups={[
            {
              title: t("relations.add.other_group"),
              options: ends.map((item) => ({
                value: item.profile_id,
                label: item.title,
                description: typeName(item.type_code),
              })),
            },
          ]}
          bind:value={otherId}
        />
        {#if tried && !other}
          {@render alert(t("relations.add.other_missing"))}
        {:else if draft && issue?.field === "target_id"}
          {@render alert(
            t("relations.issue.cycle", {
              relation: sentence(board, draft),
              source: profileName(draft.source_id),
              target: profileName(draft.target_id),
            }),
          )}
        {/if}
      </div>
    {:else}
      <p class="hint">{t("relations.add.hint")}</p>
    {/if}
    {#if asksSide && other}
      <div class="line">
        <span>{t("relations.add.side")}</span>
        <SegmentedControl
          label={t("relations.add.side")}
          options={[
            {
              value: "out",
              label: t("relations.add.side_pair", {
                source: profile.title,
                target: other.title,
              }),
            },
            {
              value: "in",
              label: t("relations.add.side_pair", {
                source: other.title,
                target: profile.title,
              }),
            },
          ]}
          value={side}
          onchange={(next: Side) => (side = next)}
        />
      </div>
    {/if}
    {#if variants.length > 0}
      <div class="line">
        <span>{t("relations.add.variant")}</span>
        <SegmentedControl
          label={t("relations.add.variant")}
          options={variants.map((item) => ({ value: item, label: item }))}
          value={draft?.variant ?? (variant || (variants[0] ?? ""))}
          onchange={(next: string) => (variant = next)}
        />
      </div>
    {/if}
    <div>
      <Dropdown
        label={t("relations.span.from")}
        options={starts}
        bind:value={from}
      />
    </div>
    {#if draft}
      <p class="preview" data-preview>
        {draft.spans[0]
          ? t("relations.add.preview_from", {
              relation: sentence(board, draft),
              start: boundName(board, draft.spans[0].start),
            })
          : t("relations.add.preview", { relation: sentence(board, draft) })}
      </p>
    {/if}
  </form>
  {#snippet footer()}
    <Button
      label={t("relations.dialog.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      label={t("relations.add.save")}
      variant="primary"
      type="submit"
      form={id}
    />
  {/snippet}
</Dialog>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .line,
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  ul {
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    justify-content: space-between;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .hint,
  .error,
  summary {
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .hint,
  summary {
    color: var(--color-text-muted);
  }

  summary {
    min-block-size: var(--space-5);
    cursor: pointer;
  }

  summary:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .error {
    color: var(--color-error);
  }
</style>
