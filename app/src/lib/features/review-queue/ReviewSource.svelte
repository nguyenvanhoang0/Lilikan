<!-- Nơi đưa phát hiện của một công cụ về Cần xử lý (phiếu P-B81; A26 mục 3). Phát hiện đã có việc thì mở việc
     đó, không tạo việc trùng. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Band from "./Band.svelte";
  import { findExisting, type ReviewFinding, type ReviewItem } from "./queue";

  interface Props {
    story: string;
    findings: readonly ReviewFinding[];
    items: readonly ReviewItem[];
    // Số phát hiện không hiện vì công cụ của chúng đang tắt.
    hiddenCount: number;
    situation: ViewState;
    onadd: (finding: ReviewFinding) => void;
    onremove: (finding: ReviewFinding) => void;
    onopen: (item: ReviewItem) => void;
    onretry: () => void;
  }

  let {
    story,
    findings,
    items,
    hiddenCount,
    situation,
    onadd,
    onremove,
    onopen,
    onretry,
  }: Props = $props();

  const unread = $derived(situation === "busy" || situation === "locked");

  function add(finding: ReviewFinding) {
    onadd(finding);
    showToast({
      message: t("review_queue.toast.added"),
      onundo: () => {
        onremove(finding);
        showToast({ message: t("review_queue.toast.add_undone") });
      },
    });
  }
</script>

<div class="source">
  <p class="crumb">{t("review_queue.source_view.crumb", { story })}</p>
  <h1>{t("review_queue.source_view.title")}</h1>
  <p class="note">{t("review_queue.source_view.note")}</p>
  <ViewStateNotice state={situation} {onretry} onreopen={onretry} />
  {#if situation === "loading"}
    <LoadingState />
  {:else if !unread}
    {#if hiddenCount > 0}
      <Band tone="info">
        {t("review_queue.source_view.hidden", { count: hiddenCount })}
      </Band>
    {/if}
    <ul aria-label={t("review_queue.source_view.list")}>
      {#each findings as finding (`${finding.source_part}/${finding.dedupe_key}`)}
        {@const existing = findExisting(items, finding)}
        <li class:added={existing !== undefined}>
          <span class="name">
            <b>{finding.title}</b>
            <small>
              {t("review_queue.source_view.detail", {
                source: finding.source_label,
                subject: finding.subject,
              })}
            </small>
          </span>
          <!-- Một nút đổi nhãn tại chỗ để focus không mất sau lần bấm đầu. -->
          <Button
            label={existing
              ? t("review_queue.source_view.open")
              : t("review_queue.source_view.add")}
            disabled={!existing && situation === "read_only"}
            onclick={(event: MouseEvent) => {
              if (!existing) add(finding);
              // Lần bấm thứ hai của một cú bấm đúp không phải là «Mở việc».
              else if (event.detail <= 1) onopen(existing);
            }}
          />
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .source {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-5);
    font-family: var(--font-ui);
    color: var(--color-text);
  }

  .crumb,
  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  h1 {
    margin: 0;
    font-size: calc(var(--font-size-body) * 2);
    font-weight: var(--font-weight-strong);
    line-height: 1.2;
  }

  /* `.fl3`, `.fr3` của A26: thẻ rời cách nhau 8 px, danh sách rộng nhất 760 px. */
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-inline-size: 760px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .added {
    border-color: var(--color-accent);
  }

  .name {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  b,
  small {
    display: block;
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
