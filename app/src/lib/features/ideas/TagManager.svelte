<!-- Hộp «Quản lý tag…» (phiếu P-B68). Mỗi tag một dòng theo phạm vi, vì lõi giữ riêng tag trùng tên. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { TagActions } from "./actions";
  import {
    tagsByScope,
    type Idea,
    type IdeaScope,
    type ScopedTag,
  } from "./ideas";
  import { scopeLabel } from "./labels";
  import TagNameDialog from "./TagNameDialog.svelte";

  interface Props extends TagActions {
    open: boolean;
    ideas: readonly Idea[];
    tags: readonly ScopedTag[];
    scopes: readonly IdeaScope[];
    writable: boolean;
  }

  let {
    open = $bindable(),
    ideas,
    tags,
    scopes,
    writable,
    oncreatetag,
    onrenametag,
    onremovetag,
  }: Props = $props();

  let list = $state<HTMLElement>();
  let chosenScope = $state("");
  let naming = $state(false);
  let removing = $state(false);
  // Tag đang đổi tên hoặc đang hỏi bỏ; `undefined` khi tạo mới.
  let target = $state.raw<ScopedTag>();

  const rows = $derived(tagsByScope(tags, scopes));
  const scopeId = $derived(chosenScope || (scopes[0]?.id ?? ""));
  const targetScope = $derived(scopeLabel(scopes, target?.scope_id ?? scopeId));
  // Lõi xóa liên kết của mọi ý, kể cả ý Lưu trữ, nên đếm hết.
  const usedBy = $derived(
    ideas.filter((idea) => idea.tags.some((tag) => tag.id === target?.id))
      .length,
  );

  function ask(tag: ScopedTag): void {
    target = tag;
    removing = true;
  }

  function name(tag?: ScopedTag): void {
    target = tag;
    naming = true;
  }

  function submitName(value: string): boolean {
    if (target) return onrenametag(target.id, value);
    // Trả về tag đã có nghĩa là tên trùng, không có gì được tạo.
    const known = tags;
    const { id } = oncreatetag(scopeId, value);
    return !known.some((tag) => tag.id === id);
  }

  // Hàng của tag vừa bỏ không còn để nhận lại focus.
  async function remove(): Promise<void> {
    if (target) onremovetag(target.id);
    removing = false;
    await tick();
    list?.focus();
  }
</script>

<Dialog bind:open title={t("ideas.tags.title")} size="medium">
  <div class="body">
    <p>{t("ideas.tags.hint")}</p>
    <div
      class="list"
      role="group"
      tabindex="-1"
      aria-label={t("ideas.tags.list")}
      bind:this={list}
    >
      {#if rows.length === 0}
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
      <Dropdown
        label={t("ideas.tags.scope")}
        options={scopes.map(({ id, label }) => ({ value: id, label }))}
        value={scopeId}
        disabled={!writable}
        onchange={(value: string) => (chosenScope = value)}
      />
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
  scope={targetScope}
  initial={target?.name}
  onsubmit={submitName}
/>

<Dialog
  bind:open={removing}
  title={t("ideas.tags.remove_title", { name: target?.name ?? "" })}
>
  <p>
    {usedBy > 0
      ? t("ideas.tags.remove_count", { count: usedBy, scope: targetScope })
      : t("ideas.tags.remove_unused", { scope: targetScope })}
  </p>
  {#snippet footer()}
    <Button
      label={t("ideas.tag_name.cancel")}
      onclick={() => (removing = false)}
    />
    <Button variant="primary" label={t("ideas.tags.remove")} onclick={remove} />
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
