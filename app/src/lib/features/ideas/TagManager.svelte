<!-- Hộp «Quản lý tag…» (phiếu P-B68). Mỗi tag một dòng theo phạm vi, vì lõi giữ riêng tag trùng tên. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { TagManagerActions } from "./actions";
  import { message } from "./idea-editor.svelte";
  import { tagsByScope, type IdeaScope, type ScopedTag } from "./ideas";
  import { scopeLabel } from "./labels";
  import TagNameDialog from "./TagNameDialog.svelte";

  interface Props extends TagManagerActions {
    open: boolean;
    tags: readonly ScopedTag[];
    scopes: readonly IdeaScope[];
    writable: boolean;
    // Phạm vi của tag mới. Có `onscope` thì danh sách cũng chỉ gồm phạm vi này.
    scope?: string;
    onscope?: (scopeId: string) => void;
    // Phạm vi Thư viện: tag ở đó nằm được ở ý của mọi Truyện, nên số ý không kể riêng của phạm vi nào.
    library?: string;
    loading?: boolean;
    // Câu nói vì sao không đọc hoặc không ghi được ở phạm vi này.
    problem?: string;
    onretry?: () => void;
  }

  let {
    open = $bindable(),
    tags,
    scopes,
    writable,
    scope = $bindable(""),
    onscope,
    library,
    loading = false,
    problem,
    onretry,
    oncreate,
    onrename,
    onremove,
    oncount,
  }: Props = $props();

  let list = $state<HTMLElement>();
  let naming = $state(false);
  let removing = $state(false);
  let sending = $state(false);
  let usedBy = $state<number>();
  let error = $state<string>();
  let counting = 0;
  // Tag đang đổi tên hoặc đang hỏi bỏ; `undefined` khi tạo mới.
  let target = $state.raw<ScopedTag>();

  const rows = $derived(tagsByScope(tags, scopes));
  const scopeId = $derived(scope || (scopes[0]?.id ?? ""));
  const targetScope = $derived(scopeLabel(scopes, target?.scope_id ?? scopeId));

  const everywhere = $derived(
    library !== undefined && target?.scope_id === library,
  );

  // Phải biết số ý bị ảnh hưởng rồi mới cho bỏ.
  async function count(tag: ScopedTag): Promise<void> {
    const current = ++counting;
    usedBy = error = undefined;
    try {
      const result = await oncount(tag);
      if (current === counting) usedBy = result;
    } catch (failure) {
      if (current === counting) error = message(failure);
    }
  }

  function ask(tag: ScopedTag): void {
    target = tag;
    removing = true;
    void count(tag);
  }

  function name(tag?: ScopedTag): void {
    target = tag;
    naming = true;
  }

  const submitName = (value: string) =>
    target ? onrename(target, value) : oncreate(scopeId, value);

  // Hàng của tag vừa bỏ không còn để nhận lại focus.
  async function remove(): Promise<void> {
    if (!target || sending) return;
    if (usedBy === undefined) {
      await count(target);
      return;
    }
    sending = true;
    error = await onremove(target);
    sending = false;
    if (error !== undefined) return;
    removing = false;
    await tick();
    list?.focus();
  }
</script>

{#snippet picker(label: string, disabled: boolean)}
  <Dropdown
    {label}
    options={scopes.map(({ id, label }) => ({ value: id, label }))}
    value={scopeId}
    {disabled}
    onchange={(value: string) => {
      scope = value;
      onscope?.(value);
    }}
  />
{/snippet}

<Dialog bind:open title={t("ideas.tags.title")} size="medium">
  <div class="body">
    <p>{t("ideas.tags.hint")}</p>
    {#if onscope}
      <div>{@render picker(t("ideas.filter.scope"), false)}</div>
    {/if}
    {#if problem}
      <div role="alert">
        {problem}
        {#if onretry}
          <Button label={t("ideas.live.retry")} onclick={onretry} />
        {/if}
      </div>
    {/if}
    <div
      class="list"
      role="group"
      tabindex="-1"
      aria-label={t("ideas.tags.list")}
      bind:this={list}
    >
      {#if loading}
        <p role="status">{t("ideas.tags.loading")}</p>
      {:else if rows.length === 0 && !onretry}
        <p>{t("ideas.tags.empty")}</p>
      {/if}
      {#each rows as { tag, scope } (tag.id)}
        <div
          class="row"
          role="group"
          aria-label={`${tag.name} · ${scope.label}`}
          data-tag={tag.id}
        >
          <span class="name">
            <b>{tag.name}</b>
            <small>{scope.label}</small>
          </span>
          <Button
            label={t("ideas.tags.rename")}
            disabled={!writable}
            onclick={() => name(tag)}
          />
          <Button
            label={t("ideas.tags.remove")}
            disabled={!writable}
            onclick={() => ask(tag)}
          />
        </div>
      {/each}
    </div>
    <div class="add">
      {#if !onscope}
        {@render picker(t("ideas.tags.scope"), !writable)}
      {/if}
      <Button
        label={t("ideas.tags.add")}
        disabled={!writable}
        onclick={() => name()}
      />
    </div>
  </div>
</Dialog>

<TagNameDialog
  bind:open={naming}
  title={target
    ? t("ideas.tag_name.rename_title", { name: target.name })
    : t("ideas.tag_name.create_title", { scope: targetScope })}
  submitLabel={t(target ? "ideas.tag_name.rename" : "ideas.tag_name.create")}
  initial={target?.name}
  onsubmit={submitName}
/>

<Dialog
  bind:open={removing}
  title={t("ideas.tags.remove_title", { name: target?.name ?? "" })}
  busy={sending}
>
  {#if usedBy === undefined}
    {#if !error}<p role="status">{t("ideas.tags.counting")}</p>{/if}
  {:else}
    <p>
      {usedBy > 0
        ? t(
            everywhere
              ? "ideas.tags.remove_count_library"
              : "ideas.tags.remove_count",
            { count: usedBy, scope: targetScope },
          )
        : t(
            everywhere
              ? "ideas.tags.remove_unused_library"
              : "ideas.tags.remove_unused",
            { scope: targetScope },
          )}
    </p>
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#snippet footer()}
    <Button
      label={t("ideas.tag_name.cancel")}
      disabled={sending}
      onclick={() => (removing = false)}
    />
    <Button
      variant="primary"
      label={t(error ? "ideas.live.retry" : "ideas.tags.remove")}
      disabled={usedBy === undefined && !error}
      busy={sending}
      onclick={() => void remove()}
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

  .list {
    max-block-size: calc(var(--space-8) * 4);
    overflow-y: auto;
    border-block: var(--border-width) solid var(--color-line);
  }

  .list:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-block: var(--space-2);
  }

  .row + .row {
    border-block-start: var(--border-width) solid var(--color-line);
  }

  .name {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .name b {
    font-weight: var(--font-weight-medium);
  }

  .name small {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .add {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
