<!-- Các lượt gộp chưa hoàn tác của hồ sơ đang mở, mới nhất trước (phiếu P-E30). Đọc từ kho nên còn sau khi mở lại
     app, khác với Hoàn tác trong thông báo. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import Button from "../../ui/basic/Button.svelte";
  import type { WikiMergeEntry } from "../../types/gen/WikiMergeEntry";
  import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
  import { errorText } from "./live";
  import { blockedText, isOutdated, type ProfileMerger } from "./merge";
  import NoticeBand from "./NoticeBand.svelte";

  interface Props {
    // Đối tượng mới sau mỗi lượt ghi, nên danh sách đọc lại theo nó.
    profile: WikiProfileGetRes;
    merger: ProfileMerger;
    // Kho chỉ đọc hoặc Wiki tắt.
    disabled: boolean;
    // Hàng vừa bấm sẽ biến mất, nơi dùng nhận lại focus.
    onundone: () => void;
  }

  let { profile, merger, disabled, onundone }: Props = $props();

  const commands = appCommands();
  const ops = new PendingOp();
  let items = $state.raw<readonly WikiMergeEntry[]>([]);
  let running = $state<string>();
  // Lỗi đang hiện; có `again` khi thử lại còn ý nghĩa.
  let notice = $state.raw<{ message: string; again?: () => void }>();
  let attempt = $state(0);
  let left = false;
  onMount(() => () => (left = true));

  const nameOf = (entry: WikiMergeEntry): string =>
    entry.source_title ?? t("wiki_browse.deleted");

  $effect(() => {
    const { id } = profile;
    void attempt;
    let active = true;
    untrack(() => (notice = undefined));
    commands
      .wikiMergeList({ profile_id: id })
      .then((res) => {
        if (active) items = res.items;
      })
      .catch((error: unknown) => {
        if (active)
          notice = { message: errorText(error), again: () => attempt++ };
      });
    return () => {
      active = false;
    };
  });

  function whyNot(entry: WikiMergeEntry): string | undefined {
    if (entry.can_undo) return undefined;
    const first = items.find(
      ({ merge_id }) => merge_id === entry.blocked_by_merge_id,
    );
    return first ? blockedText(first) : t("wiki_browse.merge.undo_closed");
  }

  async function undo(entry: WikiMergeEntry): Promise<void> {
    if (running) return;
    const { id } = profile;
    running = entry.merge_id;
    notice = undefined;
    try {
      await merger.undo(ops, entry, nameOf(entry), id);
      if (!left) onundone();
    } catch (error) {
      const message = await merger.undoError(error, id);
      // Rời trang giữa lúc hoàn tác thì dải báo không còn ai thấy.
      if (left) showToast({ message });
      notice = isOutdated(error)
        ? { message }
        : { message, again: () => void undo(entry) };
    } finally {
      running = undefined;
    }
  }
</script>

{#if notice}
  {@const { message, again } = notice}
  {#snippet actions()}
    {#if again}<Button label={t("wiki_browse.retry")} onclick={again} />{/if}
  {/snippet}
  <NoticeBand tone="error" {message} {actions} />
{/if}
{#if items.length > 0}
  <ul aria-label={t("wiki_browse.merge.log")}>
    {#each items as entry (entry.merge_id)}
      {@const reason = whyNot(entry)}
      <li>
        <span>
          {t("wiki_browse.merge.logged", { name: nameOf(entry) })}
          {#if reason}<small>{reason}</small>{/if}
        </span>
        <button
          type="button"
          aria-label={t("wiki_browse.merge.undo_named", {
            name: nameOf(entry),
          })}
          aria-busy={running === entry.merge_id || undefined}
          disabled={disabled || reason !== undefined}
          onclick={() => void undo(entry)}
        >
          {t("wiki_browse.merge.undo")}
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-3);
    min-block-size: var(--space-5);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  span {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  small {
    display: block;
    font: inherit;
  }

  button {
    min-block-size: var(--space-5);
    padding: 0 var(--space-1);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    cursor: pointer;
  }

  button:disabled {
    color: var(--color-text-muted);
    cursor: default;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
