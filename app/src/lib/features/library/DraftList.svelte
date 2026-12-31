<!-- Các dòng bản thảo của một chỗ chứa (phiếu P-B59, B1 `.sh-rows`): tên hoặc chữ đầu in mờ, lần sửa cuối. Lượt đầu
     do trang tải cùng nội dung của nó; «Hiện thêm» tải tiếp mỗi lần một lượt. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { Draft } from "../../types/gen/Draft";
  import type { LibDraftListRes } from "../../types/gen/LibDraftListRes";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import { draftStandIn, editedText } from "./draft-text";
  import type { DraftHome, LibraryAdapter } from "./library-adapter";

  interface Props {
    library: LibraryAdapter;
    home: DraftHome;
    first: LibDraftListRes;
    docHref: (target: DocTarget) => string;
    // Dòng phụ dưới tên, đã dịch.
    note?: string;
    // Câu khi chưa có bản thảo nào, đã dịch.
    empty?: string;
    // Các lệnh ở cuối mỗi dòng (phiếu P-B60, P-E33). `index` là chỗ của dòng, để trả focus sau khi dòng rời danh sách.
    actions?: readonly {
      label: string;
      locked: boolean;
      run: (draft: Draft, index: number) => void;
    }[];
  }

  let {
    library,
    home,
    first,
    docHref,
    note,
    empty = t("library.draft.none"),
    actions = [],
  }: Props = $props();

  let more = $state.raw<readonly Draft[]>([]);
  // Vị trí lượt kế và tổng theo lượt tải sau cùng; `null` là mới có lượt đầu.
  let latest = $state.raw<{ next: number; total: number } | null>(null);
  let loading = $state(false);
  let error = $state.raw<unknown>(null);
  let list = $state<HTMLUListElement>();

  // Lượt đầu có thể được đọc lại ngầm sau khi đã «Hiện thêm»: dòng có ở lượt đầu thì không lặp lại (phiếu P-E79).
  const drafts = $derived.by(() => {
    const known = new Set(first.drafts.map(({ doc_id }) => doc_id));
    return [...first.drafts, ...more.filter((d) => !known.has(d.doc_id))];
  });
  const next = $derived(latest?.next ?? first.drafts.length);
  const total = $derived(latest?.total ?? first.total);

  async function showMore() {
    if (loading) return;
    loading = true;
    error = null;
    const shown = drafts.length;
    try {
      const page = await library.listDrafts(home, next);
      // Thứ tự có thể đổi giữa hai lượt tải: dòng đã hiện thì không hiện lại.
      const known = new Set(drafts.map((draft) => draft.doc_id));
      more = [...more, ...page.drafts.filter((d) => !known.has(d.doc_id))];
      latest = {
        next: page.drafts.length === 0 ? page.total : next + page.drafts.length,
        total: page.total,
      };
    } catch (received) {
      error = received;
      return;
    } finally {
      loading = false;
    }
    // Hết dòng thì nút biến mất: focus sang dòng mới đầu tiên.
    if (next < total) return;
    await tick();
    list?.querySelectorAll<HTMLElement>("a")[shown]?.focus();
  }

  // Focus vào dòng ở chỗ `index`, hoặc dòng cuối khi danh sách ngắn hơn. `false` là không còn dòng nào.
  export function focusRow(index: number): boolean {
    const links = list?.querySelectorAll<HTMLElement>("a") ?? [];
    const link = links[Math.min(index, links.length - 1)];
    link?.focus();
    return link !== undefined;
  }
</script>

{#if drafts.length === 0}
  <p class="empty">{empty}</p>
{:else}
  <ul bind:this={list}>
    {#each drafts as draft, index (draft.doc_id)}
      <li>
        <a
          href={docHref({
            context_id: home.context_id,
            doc_id: draft.doc_id,
          })}
        >
          <span class="text">
            <span class="name" class:stand-in={draft.title === ""}>
              {draft.title || draftStandIn(draft.first_line)}
            </span>
            {#if note}<small>{note}</small>{/if}
          </span>
          <time datetime={new Date(draft.updated_utc_ms).toISOString()}>
            {editedText(draft.updated_utc_ms)}
          </time>
        </a>
        {#each actions as action (action.label)}
          <Button
            label={action.label}
            disabled={action.locked}
            onclick={() => action.run(draft, index)}
          />
        {/each}
      </li>
    {/each}
  </ul>
  {#if error !== null}
    <ErrorState {error} onretry={() => void showMore()} />
  {/if}
  {#if next < total}
    <div class="more">
      <Button
        label={t("library.draft.more")}
        busy={loading}
        onclick={() => void showMore()}
      />
    </div>
  {/if}
{/if}

<style>
  .empty {
    margin: 0;
    color: var(--color-text-muted);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  a {
    display: flex;
    flex: 1 1 calc(var(--space-8) * 4);
    min-inline-size: 0;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-1);
    color: inherit;
    text-decoration: none;
  }

  a:hover {
    background: var(--color-selected);
  }

  a:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
  }

  .name {
    font-weight: var(--font-weight-strong);
    overflow-wrap: anywhere;
  }

  .stand-in {
    font-weight: var(--font-weight-regular);
    color: var(--color-text-muted);
  }

  small,
  time {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    color: var(--color-text-muted);
  }

  time {
    flex: none;
  }

  .more {
    margin-block-start: var(--space-3);
  }
</style>
