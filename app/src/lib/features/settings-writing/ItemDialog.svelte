<!-- Hộp thêm, sửa hoặc ẩn một mục của bộ danh sách (phiếu P-B78, A22 mục 2). Mục đang dùng qua bước xem trước. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { COLOR_TOKENS } from "./colors";
  import { useCount } from "./labels";
  import {
    COLOR_CODES,
    findDuplicate,
    numberedName,
    union,
    type ColorCode,
    type ListChange,
    type ListCode,
    type ListItemView,
  } from "./lists";
  import type { SetDialogHandle } from "./set-dialog";
  import SetDialog from "./SetDialog.svelte";

  interface Props {
    items: readonly ListItemView[];
    list: ListCode;
    crumb: string;
    // Mục đang sửa hoặc ẩn; rỗng là thêm mới.
    item: ListItemView | null;
    hiding?: boolean;
    // Số Truyện tham chiếu bị ảnh hưởng; `null` khi sửa Bản riêng của một Truyện.
    references: number | null;
    // Hộp đã đóng; `null` là không đổi gì.
    onclosed: (change: ListChange | null) => void;
  }

  let {
    items,
    list,
    crumb,
    item,
    hiding = false,
    references,
    onclosed,
  }: Props = $props();

  const before = untrack(() => item);
  let name = $state(before?.name ?? "");
  let color = $state<ColorCode>(before?.color ?? "default");
  // Thay đổi đang chờ ở bước xem trước.
  let pending = $state.raw<ListChange | null>(
    untrack(() => (hiding && before ? { kind: "hide", id: before.id } : null)),
  );
  let renaming = $state(false);
  let result: ListChange | null = null;
  let box: SetDialogHandle;
  let field: HTMLElement | undefined = $state();
  const group = $props.id();

  const title = $derived(name.trim());
  const ownId = before?.id ?? null;
  const duplicate = $derived(findDuplicate(items, name, ownId));
  const blocked = $derived(
    title === "" ||
      duplicate !== undefined ||
      (title === before?.name && color === before.color),
  );
  const target = $derived.by(() => {
    const change = pending;
    return change?.kind === "merge"
      ? items.find((entry) => entry.id === change.target)
      : undefined;
  });

  function finish(change: ListChange): void {
    result = change;
    box.close();
  }

  function propose(change: ListChange): void {
    if (before?.usedBy.length) pending = change;
    else finish(change);
  }

  function save(next: string, keptBoth: boolean): void {
    if (!before) {
      propose({ kind: "add", name: next, color, keptBoth });
      return;
    }
    // «Giữ cả hai» có thể trả đúng tên mục đang mang: khi đó không phải đổi tên, và cùng màu thì không đổi gì.
    const renamed = next !== before.name;
    if (!renamed && color === before.color) {
      box.close();
      return;
    }
    propose({
      kind: "edit",
      id: before.id,
      name: next,
      color,
      keptBoth: keptBoth && renamed,
    });
  }

  function submit(): void {
    if (!blocked) save(title, false);
  }

  function clearName(): void {
    name = "";
    renaming = true;
    field?.querySelector("input")?.focus();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || event.repeat || isComposing(event)) return;
    event.preventDefault();
    submit();
  }

  function duplicateText(hidden: boolean): string {
    const key = hidden ? "hidden" : "text";
    return t(`settings_writing.duplicate.${key}${before ? "" : "_new"}`, {
      name: duplicate?.name ?? "",
    });
  }

  function previewHead(change: ListChange): string {
    const from = before?.name ?? "";
    if (change.kind === "merge")
      return t("settings_writing.preview.merge", {
        from,
        name: target?.name ?? "",
      });
    if (change.kind !== "edit")
      return t("settings_writing.preview.hide", { name: from });
    const colorName = t(`settings_writing.color.${change.color}`);
    if (change.name === from)
      return t("settings_writing.preview.color", {
        name: from,
        color: colorName,
      });
    return change.color === before?.color
      ? t("settings_writing.preview.rename", { from, name: change.name })
      : t("settings_writing.preview.rename_color", {
          from,
          name: change.name,
          color: colorName,
        });
  }

  const uses = $derived(useCount(list, before?.usedBy.length ?? 0));
  const heading = $derived.by(() => {
    if (pending) return t("settings_writing.edit.title_preview");
    return t(
      before
        ? "settings_writing.edit.title"
        : "settings_writing.edit.title_new",
    );
  });
</script>

<SetDialog
  bind:this={box}
  title={heading}
  {crumb}
  step={pending ? "preview" : "edit"}
  selectOnOpen={before !== null}
  onclosed={() => onclosed(result)}
>
  {#if pending}
    <div class="preview" tabindex="-1" role="group" data-focus>
      <strong>{previewHead(pending)}</strong>
      <span>
        {references === null
          ? t("settings_writing.preview.story", { uses })
          : t("settings_writing.preview.references", {
              count: references,
              uses,
            })}
      </span>
      {#if target}
        <span>
          {t("settings_writing.preview.merge_text", {
            moved: uses,
            name: target.name,
            total: useCount(
              list,
              union(target.usedBy, before?.usedBy ?? []).length,
            ),
          })}
        </span>
        {#if target.hidden}
          <span>
            {t("settings_writing.preview.merge_shown", { name: target.name })}
          </span>
        {/if}
      {:else if pending.kind === "hide"}
        <span>{t("settings_writing.preview.hide_text")}</span>
      {/if}
      {#if references !== null}
        <span>{t("settings_writing.preview.library_text")}</span>
      {/if}
    </div>
  {:else}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div bind:this={field} data-focus {onkeydown}>
      <TextField
        label={t("settings_writing.edit.name")}
        bind:value={name}
        hint={renaming && !title
          ? t("settings_writing.duplicate.rename_hint")
          : undefined}
      />
    </div>
    {#if duplicate}
      <div class="duplicate" role="status">
        <p>{duplicateText(duplicate.hidden)}</p>
        <Button
          label={t("settings_writing.duplicate.merge")}
          onclick={() =>
            propose({ kind: "merge", id: ownId, target: duplicate.id })}
        />
        <Button
          label={t("settings_writing.duplicate.rename")}
          onclick={clearName}
        />
        <Button
          label={t("settings_writing.duplicate.keep")}
          onclick={() => save(numberedName(items, title, ownId), true)}
        />
      </div>
    {/if}
    <div class="color-row">
      <span id={`${group}-color`}>{t("settings_writing.color.label")}</span>
      <div
        class="swatches"
        role="radiogroup"
        aria-labelledby={`${group}-color`}
      >
        {#each COLOR_CODES as code (code)}
          <label
            title={t(`settings_writing.color.${code}`)}
            style:--item-color={COLOR_TOKENS[code]}
          >
            <input
              type="radio"
              name={group}
              value={code}
              bind:group={color}
              aria-label={t(`settings_writing.color.${code}`)}
            />
          </label>
        {/each}
      </div>
    </div>
  {/if}

  {#snippet footer()}
    {#if pending}
      {#if pending.kind !== "hide"}
        <span class="back">
          <Button
            label={t("settings_writing.edit.back")}
            onclick={() => (pending = null)}
          />
        </span>
      {/if}
      <Button
        label={t("settings_writing.edit.cancel")}
        onclick={() => box.close()}
      />
      <Button
        label={t("settings_writing.edit.apply_preview")}
        variant="primary"
        onclick={(event: MouseEvent) => {
          // Nút này hiện đúng chỗ nút «Tiếp»: lần bấm thứ hai của cú bấm đúp chưa phải là đồng ý.
          if (pending && event.detail <= 1) finish(pending);
        }}
      />
    {:else}
      <Button
        label={t("settings_writing.edit.cancel")}
        onclick={() => box.close()}
      />
      <Button
        label={before?.usedBy.length
          ? t("settings_writing.edit.next")
          : t("settings_writing.edit.apply")}
        variant="primary"
        disabled={blocked}
        onclick={submit}
      />
    {/if}
  {/snippet}
</SetDialog>

<style>
  .preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    outline: 0;
    overflow-wrap: anywhere;
  }

  .preview span {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .duplicate {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-block-start: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-warning) 28%, transparent);
    border-radius: var(--radius-control);
    background: var(--color-warning-bg);
  }

  .duplicate p {
    flex: 1 1 100%;
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .color-row {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-block-start: var(--space-4);
    color: var(--color-text-muted);
  }

  .swatches {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }

  .swatches label {
    inline-size: calc(var(--space-5) + var(--space-1) / 2);
    block-size: calc(var(--space-5) + var(--space-1) / 2);
    box-sizing: border-box;
    border: var(--border-width) solid var(--color-text-muted);
    border-radius: var(--radius-pill);
    background: var(--item-color);
    cursor: pointer;
  }

  .swatches label:has(:checked) {
    box-shadow:
      0 0 0 var(--focus-ring-width) var(--color-paper),
      0 0 0 var(--space-1) var(--color-accent);
  }

  .swatches label:has(:focus-visible) {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--space-1) + var(--border-width));
  }

  .swatches input {
    inline-size: 100%;
    block-size: 100%;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  .back {
    margin-inline-end: auto;
  }

  @media (forced-colors: active) {
    .swatches label {
      forced-color-adjust: none;
    }

    .swatches label:has(:checked) {
      outline: var(--focus-ring-width) solid Highlight;
      outline-offset: var(--focus-ring-width);
    }

    .swatches label:has(:focus-visible) {
      outline-width: var(--space-1);
    }
  }
</style>
