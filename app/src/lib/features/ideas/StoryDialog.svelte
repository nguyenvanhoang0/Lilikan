<!-- Hộp chọn Truyện cho «Dùng trong Truyện…» và «Sao chép để dùng riêng…» (phiếu P-F12). Truyện không chọn được vẫn
     hiện, mờ và nói lý do. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../../ui/basic/Button.svelte";
  import { nextIndex } from "../../ui/basic/roving";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import type { AttachOutcome } from "./actions";
  import { message } from "./idea-editor.svelte";
  import type { IdeaScope } from "./ideas";

  // `reason` có chữ thì Truyện đó không chọn được.
  type Row = IdeaScope & { readonly reason?: string };

  interface Props {
    open: boolean;
    title: string;
    crumb: string;
    hint: string;
    submitLabel: string;
    load: () => Promise<readonly Row[]>;
    // Trả câu lỗi thì hộp ở lại. Trả hàm là đã xong: hàm chạy sau khi hộp đóng và trả focus.
    onsubmit: (story: IdeaScope) => Promise<AttachOutcome>;
  }

  let {
    open = $bindable(),
    title,
    crumb,
    hint,
    submitLabel,
    load,
    onsubmit,
  }: Props = $props();

  let rows = $state.raw<readonly Row[]>([]);
  let query = $state("");
  let chosen = $state("");
  let loading = $state(false);
  let sending = $state(false);
  let loadError = $state("");
  let error = $state("");
  let list = $state<HTMLElement>();
  let generation = 0;

  const visible = $derived.by(() => {
    const needle = foldVi(query.trim());
    return rows.filter((row) => foldVi(row.label).includes(needle));
  });
  const target = $derived(
    visible.find((row) => row.id === chosen && !row.reason),
  );
  const entry = $derived(
    Math.max(
      0,
      visible.findIndex((row) => row.id === chosen),
    ),
  );

  $effect(() => {
    if (open) untrack(() => void read());
    else generation += 1;
  });

  async function read(): Promise<void> {
    const current = ++generation;
    rows = [];
    query = chosen = loadError = error = "";
    loading = true;
    try {
      const result = await load();
      if (current === generation) rows = result;
    } catch (problem) {
      if (current === generation) loadError = message(problem);
    } finally {
      if (current === generation) loading = false;
    }
  }

  function choose(row: Row): void {
    if (sending || row.reason) return;
    chosen = row.id;
    error = "";
  }

  function onKeydown(event: KeyboardEvent, index: number): void {
    const row = visible[index];
    if (row && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      choose(row);
      return;
    }
    const next = nextIndex(event.key, index, visible.length, "vertical");
    if (next === null) return;
    event.preventDefault();
    list?.querySelectorAll<HTMLElement>('[role="option"]')[next]?.focus();
  }

  async function submit(): Promise<void> {
    const sent = target;
    if (!sent || sending) return;
    sending = true;
    error = "";
    const outcome = await onsubmit(sent);
    sending = false;
    if (typeof outcome === "string") {
      error = outcome;
      return;
    }
    open = false;
    await tick();
    outcome();
  }
</script>

<Dialog bind:open {title} size="medium" busy={sending}>
  <div class="body">
    <p class="crumb">{crumb}</p>
    <p>{hint}</p>
    <TextField
      label={t("ideas.stories.search")}
      bind:value={query}
      disabled={sending}
    />
    {#if loading}
      <p role="status">{t("ideas.stories.loading")}</p>
    {:else if loadError}
      <div role="alert">
        {loadError}
        <Button label={t("ideas.live.retry")} onclick={() => void read()} />
      </div>
    {:else if visible.length === 0}
      <p>{t(rows.length ? "ideas.stories.no_match" : "ideas.stories.empty")}</p>
    {:else}
      <ul role="listbox" aria-label={t("ideas.stories.label")} bind:this={list}>
        {#each visible as row, index (row.id)}
          <li
            role="option"
            tabindex={index === entry ? 0 : -1}
            aria-selected={row.id === chosen}
            aria-disabled={row.reason ? true : undefined}
            onclick={() => choose(row)}
            onkeydown={(event) => onKeydown(event, index)}
          >
            <span>{row.label}</span>
            {#if row.reason}<small>{row.reason}</small>{/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
  </div>
  {#snippet footer()}
    <Button
      label={t("ideas.attach.cancel")}
      disabled={sending}
      onclick={() => (open = false)}
    />
    <Button
      variant="primary"
      label={error ? t("ideas.live.retry") : submitLabel}
      disabled={!target}
      busy={sending}
      onclick={() => void submit()}
    />
  {/snippet}
</Dialog>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  p,
  ul {
    margin: 0;
    padding: 0;
    overflow-wrap: anywhere;
  }

  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Chỉ danh sách cuộn, nên nút chính luôn ở trong hộp. */
  ul {
    max-block-size: calc(var(--space-8) * 3);
    overflow-y: auto;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
  }

  li {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2);
    cursor: pointer;
    list-style: none;
  }

  li span {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  li small {
    flex: none;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  li[aria-selected="true"] {
    background: var(--color-selected);
  }

  li[aria-disabled] {
    color: var(--color-text-muted);
    cursor: default;
  }

  li:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }
</style>
