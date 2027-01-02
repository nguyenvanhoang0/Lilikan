<!-- «Lấy từ Truyện khác…» của bảng thuật ngữ (phiếu P-G91): chọn Truyện, xem trước rồi lấy một lượt. Lõi chép các
     mục Đã duyệt, hai bảng về sau riêng nhau. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { TrTermCopyFrom } from "../../types/gen/TrTermCopyFrom";
  import type { TrTermCopyPreview } from "../../types/gen/TrTermCopyPreview";
  import type { TrTermPair } from "../../types/gen/TrTermPair";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import StoryDialog from "../../ui/overlay/StoryDialog.svelte";
  import { copyRows, type CopiedTerms } from "./copy-terms";
  import { errorText, longPair, NAMES_SHOWN, namesText } from "./labels";
  import type { TermCommands } from "./terms";

  interface Props {
    open: boolean;
    commands: Pick<TermCommands, "trTermCopy" | "trTermCopyPreview">;
    story: StoryId;
    // Trống khi bảng chưa có cặp nào: mỗi cặp của Truyện kia là một dòng để chọn.
    pair: TrTermPair | null;
    onerror: (cause: unknown) => void;
    oncopied: (copied: CopiedTerms) => void;
    // Bỏ hộp khi chưa biết lõi đã ghi hay chưa.
    onabandoned: () => void;
  }

  let {
    open = $bindable(),
    commands,
    story,
    pair,
    onerror,
    oncopied,
    onabandoned,
  }: Props = $props();

  interface Chosen {
    readonly from: TrTermCopyFrom;
    readonly title: string;
    readonly preview: TrTermCopyPreview;
  }

  // Giữ qua các lần mở hộp: lượt mất phản hồi rồi mở lại vẫn gửi đúng lượt cũ.
  const ops = new PendingOp();
  let sources = new Map<string, { from: TrTermCopyFrom; title: string }>();
  let chosen = $state.raw<Chosen>();
  let confirming = $state(false);
  let linking = $state(true);
  let sending = $state(false);
  let error = $state("");
  // Chưa rõ lượt trước đã ghi hay chưa: khóa lựa chọn để «Thử lại» gửi đúng lượt đó.
  let unsure = $state(false);

  async function rows() {
    const { stories } = await commands.trTermCopyPreview({
      story_id: story,
      from: null,
    });
    const found = copyRows(stories, pair);
    sources = new Map(
      found.flatMap(({ id, from, title }) =>
        from ? [[id, { from, title }] as const] : [],
      ),
    );
    return found.map(({ id, label, reason }) =>
      reason === undefined ? { id, label } : { id, label, reason },
    );
  }

  async function choose({ id }: { id: string }) {
    const source = sources.get(id);
    if (!source) return errorText(undefined);
    try {
      const { preview } = await commands.trTermCopyPreview({
        story_id: story,
        from: source.from,
      });
      if (!preview) return errorText(undefined);
      return () => {
        chosen = { ...source, preview };
        linking = true;
        error = "";
        unsure = false;
        confirming = true;
      };
    } catch (cause) {
      onerror(cause);
      return errorText(cause);
    }
  }

  async function copy(): Promise<void> {
    if (!chosen || sending) return;
    const { from, title, preview } = chosen;
    const link_profiles = linking && preview.linkable.length > 0;
    let op_id: OpId | undefined;
    sending = true;
    error = "";
    try {
      const result = await ops.run(
        JSON.stringify([story, from, link_profiles]),
        (op) => {
          op_id = op;
          return commands.trTermCopy({
            op_id: op,
            story_id: story,
            change: { kind: "copy", from, link_profiles },
          });
        },
      );
      confirming = false;
      if (op_id) oncopied({ op_id, pair: from.pair, title, result });
    } catch (cause) {
      onerror(cause);
      error = errorText(cause);
      unsure = ops.unsure;
    } finally {
      sending = false;
    }
  }

  function abandon(): void {
    confirming = false;
    if (unsure) onabandoned();
  }

  const crumb = $derived(
    pair
      ? t("translation_terms.dialog.crumb", { pair: longPair(pair) })
      : t("translation_terms.title"),
  );
  const labels = untrack(() => ({
    search: t("translation_terms.copy.search"),
    list: t("translation_terms.copy.stories"),
    loading: t("translation_terms.copy.loading"),
    empty: t("translation_terms.copy.only_story"),
    noMatch: t("translation_terms.copy.no_match"),
    cancel: t("translation_terms.dialog.cancel"),
    retry: t("translation_terms.retry"),
  }));
</script>

{#snippet named(text: string, names: readonly string[])}
  {#if names.length > NAMES_SHOWN}
    <details>
      <summary>{text}</summary>
      <ul>
        {#each names as name, index (index)}<li>{name}</li>{/each}
      </ul>
    </details>
  {:else}
    <p>{text}</p>
  {/if}
{/snippet}

<StoryDialog
  bind:open
  title={t("translation_terms.copy.title")}
  {crumb}
  hint={t("translation_terms.copy.hint")}
  submitLabel={t("translation_terms.copy.next")}
  {labels}
  load={rows}
  onsubmit={choose}
  formatError={errorText}
/>

{#if chosen}
  {@const { existing, linkable, ambiguous, terms } = chosen.preview}
  <Dialog
    bind:open={confirming}
    title={t("translation_terms.copy.preview_title", { story: chosen.title })}
    size="preview"
    busy={sending}
    oncancel={abandon}
  >
    <div class="body" data-copy-preview>
      <p class="crumb">
        {t("translation_terms.dialog.crumb", {
          pair: longPair(chosen.from.pair),
        })}
      </p>
      <p>
        {terms > 0
          ? t("translation_terms.copy.count", { count: terms })
          : t("translation_terms.copy.nothing")}
      </p>
      {#if existing.length}
        {@render named(
          t("translation_terms.copy.existing", {
            count: existing.length,
            names: namesText(existing),
          }),
          existing,
        )}
      {/if}
      {#if linkable.length}
        <div class="link">
          <Checkbox
            label={t("translation_terms.copy.link", {
              count: linkable.length,
            })}
            bind:checked={linking}
            disabled={sending || unsure}
          />
          {@render named(namesText(linkable), linkable)}
        </div>
      {/if}
      {#if ambiguous.length}
        {@render named(
          t("translation_terms.copy.ambiguous", {
            count: ambiguous.length,
            names: namesText(ambiguous),
          }),
          ambiguous,
        )}
      {/if}
      {#if error}<p role="alert">{error}</p>{/if}
    </div>
    {#snippet footer()}
      <Button
        label={t("translation_terms.dialog.cancel")}
        disabled={sending}
        onclick={abandon}
      />
      <Button
        variant="primary"
        label={error
          ? t("translation_terms.retry")
          : t("translation_terms.copy.submit", { count: terms })}
        disabled={terms === 0}
        busy={sending}
        onclick={() => void copy()}
      />
    {/snippet}
  </Dialog>
{/if}

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    overflow-wrap: anywhere;
  }

  p,
  ul {
    margin: 0;
    padding: 0;
  }

  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .link {
    display: flex;
    flex-direction: column;
  }

  /* Tên thẳng hàng với chữ của ô chọn. */
  .link > :global(:not(label)) {
    margin-inline-start: calc(var(--space-4) + var(--space-2));
    color: var(--color-text-muted);
  }

  summary {
    cursor: pointer;
  }

  /* Chỉ danh sách tên cuộn, nên nút chính luôn ở trong hộp. */
  ul {
    max-block-size: calc(var(--space-8) * 2);
    margin-block-start: var(--space-2);
    overflow-y: auto;
  }

  li {
    list-style: none;
  }
</style>
