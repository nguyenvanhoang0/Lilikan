<!-- Hộp «Gắn nơi dùng» (phiếu P-B68, P-E06; A26 mục 1): chọn Truyện rồi chọn đích trong cùng hộp. Lõi chỉ nhận
     Chương, cảnh và bản thảo. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../../ui/basic/Button.svelte";
  import { nextIndex } from "../../ui/basic/roving";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { message } from "./idea-editor.svelte";
  import type { AttachOutcome } from "./actions";
  import type { AttachTarget, IdeaScope } from "./ideas";

  interface Props {
    open: boolean;
    title: string;
    // Một Truyện thì cố định, không hiện ô chọn.
    stories: readonly IdeaScope[];
    // Mục «Bản thảo ở Thư viện» trong `stories`, nếu có.
    looseId?: string;
    attached: readonly { readonly target_id: string }[];
    load: (storyId: string) => Promise<readonly AttachTarget[]>;
    // Trả câu lỗi thì hộp ở lại. Trả hàm là đã xong: hàm chạy sau khi hộp đóng và trả focus, vì `Toast` nhớ phần
    // tử đang có focus lúc hiện.
    onsubmit: (
      target: AttachTarget,
      storyId: string,
    ) => AttachOutcome | Promise<AttachOutcome>;
    // Đích chọn sẵn lúc mở (phiếu P-E29); thiếu, hoặc đích đã gắn, thì chưa chọn gì.
    initial?: { readonly storyId: string; readonly targetId: string };
  }

  let {
    open = $bindable(),
    title,
    stories,
    looseId,
    attached,
    load,
    onsubmit,
    initial,
  }: Props = $props();

  // Truyện dài có hàng nghìn Chương: vẽ từng đợt, ô tìm vẫn xét đủ.
  const STEP = 200;

  let storyId = $state("");
  let targets = $state.raw<readonly AttachTarget[]>([]);
  let query = $state("");
  let chosen = $state("");
  let shown = $state(STEP);
  let loading = $state(false);
  let sending = $state(false);
  let loadError = $state("");
  let error = $state("");
  let list = $state<HTMLElement>();
  let generation = 0;

  const taken = $derived(new Set(attached.map((use) => use.target_id)));
  const indexed = $derived(
    targets.map((target) => ({
      target,
      folded: foldVi([target.label, target.preview ?? ""].join("\n")),
    })),
  );
  const matches = $derived.by(() => {
    const needle = foldVi(query.trim());
    return indexed
      .filter(({ folded }) => folded.includes(needle))
      .map(({ target }) => target);
  });
  const visible = $derived(matches.slice(0, shown));
  // Lượt mất phản hồi có thể đã ghi, nên đích đang báo lỗi vẫn gửi lại được dù đã thành «Đã gắn».
  const target = $derived(
    matches.find(
      (item) => item.id === chosen && (error !== "" || !taken.has(item.id)),
    ),
  );
  // Một điểm dừng Tab cho cả danh sách.
  const entry = $derived(
    Math.max(
      0,
      visible.findIndex((item) => item.id === chosen),
    ),
  );

  $effect(() => {
    if (!open) {
      generation += 1;
      return;
    }
    // Chỉ đọc khi hộp vừa mở; ý đổi trong lúc hộp mở không được xóa lựa chọn.
    untrack(
      () =>
        void read(
          stories.length === 1
            ? (stories[0]?.id ?? "")
            : (initial?.storyId ?? ""),
        ),
    );
  });

  async function read(id: string): Promise<void> {
    const current = ++generation;
    storyId = id;
    targets = [];
    query = chosen = loadError = error = "";
    shown = STEP;
    loading = id !== "";
    if (!id) return;
    try {
      const result = await load(id);
      if (current !== generation) return;
      targets = result;
      const at = result.findIndex(({ id }) => id === initial?.targetId);
      const preset = result[at];
      if (preset && !taken.has(preset.id)) {
        chosen = preset.id;
        shown = Math.max(STEP, at + 1);
        await tick();
        list
          ?.querySelector('[aria-selected="true"]')
          ?.scrollIntoView({ block: "nearest" });
      }
    } catch (problem) {
      if (current === generation) loadError = message(problem);
    } finally {
      if (current === generation) loading = false;
    }
  }

  function choose(item: AttachTarget): void {
    if (sending || taken.has(item.id)) return;
    chosen = item.id;
    error = "";
  }

  function onKeydown(event: KeyboardEvent, index: number): void {
    const item = visible[index];
    if (item && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      choose(item);
      return;
    }
    const next = nextIndex(event.key, index, visible.length, "vertical");
    if (next === null) return;
    event.preventDefault();
    list?.querySelectorAll<HTMLElement>('[role="option"]')[next]?.focus();
  }

  async function submit(): Promise<void> {
    // Giữ đích trước khi xóa lỗi, vì `target` tính lại theo lỗi.
    const sent = target;
    if (!sent || sending) return;
    sending = true;
    error = "";
    const outcome = await onsubmit(sent, storyId);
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

<Dialog bind:open title={t("ideas.attach.title")} size="medium" busy={sending}>
  <div class="body">
    <p class="crumb">{t("ideas.attach.crumb", { title })}</p>
    <p>{t("ideas.attach.hint")}</p>
    {#if stories.length > 1}
      <Dropdown
        label={t("ideas.attach.story")}
        options={[
          { value: "", label: t("ideas.attach.choose_story") },
          ...stories.map(({ id, label }) => ({ value: id, label })),
        ]}
        value={storyId}
        disabled={sending}
        onchange={(value: string) => void read(value)}
      />
    {/if}
    {#if storyId}
      <TextField
        label={t("ideas.attach.search")}
        bind:value={query}
        disabled={sending}
        oninput={() => (shown = STEP)}
      />
      {#if loading}
        <p role="status">{t("ideas.attach.loading")}</p>
      {:else if loadError}
        <div role="alert">
          {loadError}
          <Button
            label={t("ideas.live.retry")}
            onclick={() => void read(storyId)}
          />
        </div>
      {:else if visible.length === 0}
        <p>
          {t(
            targets.length
              ? "ideas.attach.no_match"
              : storyId === looseId
                ? "ideas.attach.empty_loose"
                : "ideas.attach.empty",
          )}
        </p>
      {:else}
        <div class="scroll">
          <ul
            role="listbox"
            aria-label={t("ideas.attach.target")}
            bind:this={list}
          >
            {#each visible as item, index (item.id)}
              <li
                role="option"
                tabindex={index === entry ? 0 : -1}
                aria-selected={item.id === chosen}
                aria-disabled={taken.has(item.id) || undefined}
                onclick={() => choose(item)}
                onkeydown={(event) => onKeydown(event, index)}
              >
                <span>
                  {item.label}
                  {#if item.preview}<small>{item.preview}</small>{/if}
                </span>
                <small>
                  {t(`ideas.attach.kind.${item.kind}`)}
                  {#if taken.has(item.id)}· {t("ideas.attach.taken")}{/if}
                </small>
              </li>
            {/each}
          </ul>
          {#if matches.length > shown}
            <Button
              label={t("ideas.live.more")}
              onclick={() => (shown += STEP)}
            />
          {/if}
        </div>
      {/if}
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
      label={t(error ? "ideas.live.retry" : "ideas.attach.submit")}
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
  .scroll {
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

  li span small {
    display: block;
  }

  li small {
    flex: none;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* Nền chọn chỉ hơn nền giấy chút ít, nên có thêm viền và dấu ✓. */
  li[aria-selected="true"] {
    background: var(--color-selected);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-accent);
  }

  li[aria-selected="true"]::after {
    content: "";
    flex: none;
    align-self: center;
    inline-size: var(--space-1);
    block-size: var(--space-2);
    margin-inline: var(--space-1);
    border-inline-end: var(--focus-ring-width) solid var(--color-accent);
    border-block-end: var(--focus-ring-width) solid var(--color-accent);
    transform: rotate(45deg);
  }

  li[aria-disabled] {
    color: var(--color-text-muted);
    cursor: default;
  }

  li:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  @media (forced-colors: active) {
    li[aria-selected="true"] {
      outline: var(--border-width) solid Highlight;
      outline-offset: calc(-1 * var(--border-width));
    }

    li:focus-visible {
      outline: var(--focus-ring-width) solid Highlight;
      outline-offset: calc(-1 * var(--focus-ring-width));
    }
  }
</style>
