<!-- Hàng «Tag» dưới tên và loại của trang hồ sơ (phiếu P-F17), viên tag theo hàng Tag của Ý tưởng. -->
<script lang="ts">
  import { tagKey } from "../../bridge/tag-key";
  import { t } from "../../i18n/translate";
  import type { WikiProfileTag } from "../../types/gen/WikiProfileTag";
  import Button from "../../ui/basic/Button.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { TagActions } from "./tag-actions";

  interface Props {
    tags: readonly WikiProfileTag[];
    // Không có thì chỉ xem: hồ sơ ở Lưu trữ, hoặc khung bên của Soạn thảo.
    actions?: TagActions;
    // Về danh sách đã lọc theo tag; không có thì tên tag là chữ thường.
    onopen?: (name: string) => void;
  }

  let { tags, actions, onopen }: Props = $props();

  // Tên tag do tác giả đặt nên mã mục mang tiền tố, không lẫn với mục «Tạo tag mới…».
  const NEW_TAG = "new";
  const TAG = "tag:";
  const uid = $props.id();
  let heading = $state<HTMLElement>();

  const free = $derived.by(() => {
    const own = new Set(
      tags.filter(({ merged }) => !merged).map(({ name }) => tagKey(name)),
    );
    return (actions?.known ?? []).filter((name) => !own.has(tagKey(name)));
  });

  function select(id: string): void {
    if (id === NEW_TAG) actions?.oncreate();
    else actions?.onadd(id.slice(TAG.length));
  }

  function remove(name: string): void {
    // Nút × mất theo viên tag. Đưa focus về nhãn trước, để thông báo trả focus về chỗ còn đó sau Hoàn tác.
    heading?.focus();
    actions?.onremove(name);
  }
</script>

{#if tags.length > 0 || actions}
  <div class="tags" role="group" aria-labelledby={`${uid}-label`}>
    <span class="label" id={`${uid}-label`} tabindex="-1" bind:this={heading}>
      {t("wiki_browse.tag.label")}
    </span>
    {#if tags.length > 0}
      <ul>
        {#each tags as { name, merged } (name)}
          <li class:merged>
            {#if onopen}
              <button
                class="name"
                type="button"
                title={t("wiki_browse.tag.open", { name })}
                onclick={() => onopen(name)}
              >
                {name}
              </button>
            {:else}
              <span class="name">{name}</span>
            {/if}
            {#if merged}
              <small>{t("wiki_browse.names.from_merged")}</small>
            {/if}
            {#if actions}
              <button
                class="remove"
                type="button"
                disabled={actions.blocked !== undefined}
                aria-label={t("wiki_browse.tag.remove", { name })}
                title={actions.blocked ?? t("wiki_browse.tag.remove", { name })}
                onclick={() => remove(name)}
              >
                ×
              </button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if actions?.blocked}
      <span title={actions.blocked}>
        <Button label={t("wiki_browse.tag.add")} disabled />
      </span>
    {:else if actions}
      <MenuButton
        label={t("wiki_browse.tag.add")}
        items={[
          ...free.map((name) => ({ id: TAG + name, label: name })),
          {
            id: NEW_TAG,
            label: t("wiki_browse.tag.new"),
            separatorBefore: free.length > 0,
          },
        ]}
        onselect={select}
      />
    {/if}
  </div>
{/if}

<style>
  .tags,
  ul {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .tags {
    padding-inline: var(--space-3);
  }

  ul {
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .label {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .label:focus:not(:focus-visible) {
    outline: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-inline-size: 0;
    min-block-size: var(--space-5);
    padding-inline: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .merged {
    background: transparent;
    box-shadow: inset 0 0 0 var(--border-width) var(--color-line);
    color: var(--color-text-muted);
  }

  small {
    font-size: inherit;
    font-style: italic;
  }

  .name {
    min-inline-size: 0;
    overflow-wrap: anywhere;
    text-align: start;
  }

  button {
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  button.name:hover {
    text-decoration: underline;
  }

  .remove {
    flex: none;
    inline-size: var(--space-5);
    margin-inline-end: calc(-1 * var(--space-2));
  }

  .remove:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .label:focus-visible,
  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }
</style>
