<!-- Đối chiếu bản dịch: bản gốc sửa được ở khung Chính, bản dịch chỉ đọc ở khung Phụ (phiếu P-B86; M07 mục
     Đối chiếu, A26 mục 2). Hai khung đặt tuyệt đối và không bao giờ rời cây DOM khi đổi bề rộng, nên chữ, lịch
     sử hoàn tác và vị trí cuộn còn nguyên. -->
<script lang="ts">
  import { tick } from "svelte";
  import type { DocContent } from "../../editor/create-editor";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ToolOffNotice from "../../shell/ToolOffNotice.svelte";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { nextIndex } from "../../ui/basic/roving";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import CompareDialog from "./CompareDialog.svelte";
  import { FRAME_GAP, FRAME_PAD, frameWidths } from "./layout";
  import {
    canMarkReviewed,
    currentPoint,
    pointName,
    savedAt,
    sourceNote,
    sourcePoint,
    versionName,
    type Comparison,
  } from "./model";
  import Pane from "./Pane.svelte";

  type Side = "main" | "side";

  interface Props {
    comparison: Comparison;
    // Chữ lúc mở của bản gốc; sau đó editor giữ chữ đang gõ.
    originalContent: DocContent;
    languages: readonly string[];
    situation: ViewState;
    onedit: (content: DocContent) => void;
    onmark: (versionId: string) => void;
    // Trả ID phiên bản dịch vừa tạo hoặc liên kết, null khi không làm được.
    oncreate: (languageTag: string, revisionId: string) => string | null;
    onlink: (docId: string, revisionId: string) => string | null;
    onretry: () => void;
  }

  let {
    comparison,
    originalContent,
    languages,
    situation,
    onedit,
    onmark,
    oncreate,
    onlink,
    onretry,
  }: Props = $props();

  const id = $props.id();

  let width = $state(0);
  let openedId = $state<string | null>(null);
  // Khung đang thấy khi hai khung thành tab con. Luôn theo khung vừa nhận focus, kể cả lúc còn đứng cạnh nhau, để
  // thu hẹp cửa sổ không giấu khung đang gõ.
  let shown = $state<Side>("main");
  let choosing = $state(false);
  let confirming = $state(false);

  let mainPane = $state<{ focusContent(): void }>();
  let sidePane = $state<{ focusContent(): void }>();
  let mainCell = $state<HTMLElement>();
  let compareSlot = $state<HTMLElement>();

  const readOnly = $derived(situation === "read_only");
  const original = $derived(comparison.original);
  const point = $derived(currentPoint(original));
  const originalName = $derived(
    point ? versionName(original.languageTag, point.version) : original.title,
  );
  const opened = $derived(
    comparison.translations.find(({ version_id }) => version_id === openedId),
  );
  const openedName = $derived(
    opened ? versionName(opened.languageTag, opened) : "",
  );
  const openedSource = $derived(opened && sourcePoint(original, opened.source));
  const note = $derived(opened && sourceNote(original, opened));
  const markable = $derived(
    !readOnly && !!opened && canMarkReviewed(original, opened),
  );

  const widths = $derived(frameWidths(width));
  const stacked = $derived(!!opened && widths === null);
  const full = $derived(Math.max(0, width - 2 * FRAME_PAD));
  const mainWidth = $derived(opened && widths ? widths.main : full);
  const sideWidth = $derived(widths ? widths.side : full);
  const sideLeft = $derived(
    widths ? FRAME_PAD + widths.main + FRAME_GAP : FRAME_PAD,
  );
  const mainHidden = $derived(stacked && shown === "side");
  const sideHidden = $derived(stacked && shown === "main");

  async function focusPane(side: Side): Promise<void> {
    shown = side;
    await tick();
    (side === "main" ? mainPane : sidePane)?.focusContent();
  }

  async function openSide(versionId: string | null): Promise<void> {
    choosing = false;
    if (versionId === null) return;
    openedId = versionId;
    // Chờ hộp đóng và trả focus xong rồi mới chuyển sang khung vừa mở.
    await tick();
    await focusPane("side");
  }

  function focusCompare(): void {
    compareSlot?.querySelector("button")?.focus();
  }

  // Hộp rời cây DOM cùng lúc đóng nên không tự trả focus.
  async function cancelChoice(): Promise<void> {
    choosing = false;
    await tick();
    focusCompare();
  }

  async function closeSide(): Promise<void> {
    openedId = null;
    shown = "main";
    await tick();
    focusCompare();
  }

  async function mark(): Promise<void> {
    if (!opened) return;
    confirming = false;
    onmark(opened.version_id);
    // Nút «Đánh dấu đã rà» mờ đi ngay sau khi rà, nên focus chuyển vào bản dịch.
    await tick();
    sidePane?.focusContent();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key !== "F6" || event.ctrlKey || event.altKey || event.metaKey)
      return;
    if (event.defaultPrevented || isComposing(event) || !mainPane) return;
    if (choosing || confirming) return;
    event.preventDefault();
    const active = mainCell?.ownerDocument.activeElement ?? null;
    const toSide = !!opened && !!mainCell?.contains(active);
    void focusPane(toSide ? "side" : "main");
  }

  const TABS: readonly Side[] = ["main", "side"];

  function onTabKeydown(
    event: KeyboardEvent & { currentTarget: HTMLElement },
    index: number,
  ): void {
    const next = nextIndex(event.key, index, TABS.length, "horizontal");
    const side = next === null ? undefined : TABS[next];
    if (!side) return;
    event.preventDefault();
    shown = side;
    const buttons =
      event.currentTarget.parentElement?.querySelectorAll<HTMLElement>(
        '[role="tab"]',
      );
    buttons?.[next ?? 0]?.focus();
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="view">
  {#if situation === "off"}
    <div class="notice">
      <ToolOffNotice
        off={{ module: "m10_tr", story: null }}
        note={t("shell.tool_off.data_kept")}
      />
    </div>
  {:else if situation === "loading"}
    <LoadingState />
  {:else if situation === "busy"}
    <div class="notice"><ViewStateNotice state={situation} {onretry} /></div>
  {:else}
    {#if readOnly}
      <div class="notice"><ViewStateNotice state={situation} /></div>
    {/if}
    {#if stacked}
      <div class="tabs" role="tablist" aria-label={t("translation.frame.tabs")}>
        {#each TABS as side, index (side)}
          <button
            type="button"
            role="tab"
            id={`${id}-${side}-tab`}
            aria-selected={shown === side}
            aria-controls={`${id}-${side}`}
            tabindex={shown === side ? 0 : -1}
            onclick={() => (shown = side)}
            onkeydown={(event) => onTabKeydown(event, index)}
          >
            {side === "main" ? originalName : openedName}
          </button>
        {/each}
      </div>
    {/if}
    <div class="area" bind:clientWidth={width}>
      <div
        class="cell"
        class:hidden={mainHidden}
        id={`${id}-main`}
        data-frame="main"
        role={stacked ? "tabpanel" : undefined}
        aria-labelledby={stacked ? `${id}-main-tab` : undefined}
        inert={mainHidden}
        onfocusin={() => (shown = "main")}
        bind:this={mainCell}
        style:--left={`${FRAME_PAD}px`}
        style:--width={`${mainWidth}px`}
        style:--pad={`${FRAME_PAD}px`}
      >
        <Pane
          bind:this={mainPane}
          label={t("translation.frame.main", { name: originalName })}
          name={originalName}
          meta={t("translation.frame.original_meta", {
            language: original.languageTag,
            time: savedAt(point?.revision.savedUtcMs ?? 0),
          })}
          lang={original.languageTag}
          kicker={original.kicker}
          title={original.title}
          content={originalContent}
          editable={!readOnly}
          onchange={onedit}
        >
          {#snippet actions()}
            <span bind:this={compareSlot}>
              <Button
                label={t("translation.frame.compare")}
                onclick={() => (choosing = true)}
              />
            </span>
          {/snippet}
        </Pane>
      </div>
      {#if opened && note}
        <div
          class="cell"
          class:hidden={sideHidden}
          id={`${id}-side`}
          data-frame="side"
          role={stacked ? "tabpanel" : undefined}
          aria-labelledby={stacked ? `${id}-side-tab` : undefined}
          inert={sideHidden}
          onfocusin={() => (shown = "side")}
          style:--left={`${sideLeft}px`}
          style:--width={`${sideWidth}px`}
          style:--pad={`${FRAME_PAD}px`}
        >
          {#key opened.version_id}
            <Pane
              bind:this={sidePane}
              label={t("translation.frame.side", { name: openedName })}
              name={openedName}
              meta={openedSource
                ? t("translation.frame.side_meta", {
                    language: opened.languageTag,
                    source: pointName(original.languageTag, openedSource),
                  })
                : t("translation.frame.side_meta_missing", {
                    language: opened.languageTag,
                  })}
              lang={opened.languageTag}
              title={opened.title}
              content={opened.content}
              editable={false}
            >
              {#snippet actions()}
                <Button
                  label={t("translation.frame.close")}
                  iconOnly
                  onclick={() => void closeSide()}
                >
                  {#snippet icon()}×{/snippet}
                </Button>
              {/snippet}
              {#snippet notes()}
                <div class="review">
                  <span class="status" role="status">
                    <span class="chip" class:warn={note.tone === "warn"}>
                      {note.text}
                    </span>
                    {#if note.hint}<span class="hint">{note.hint}</span>{/if}
                  </span>
                  <Button
                    label={t("translation.review.mark")}
                    disabled={!markable}
                    onclick={() => (confirming = true)}
                  />
                </div>
                <p class="hint">{t("translation.scenes.none")}</p>
              {/snippet}
            </Pane>
          {/key}
        </div>
      {/if}
    </div>
  {/if}
</div>

{#if choosing}
  <CompareDialog
    {comparison}
    {languages}
    {openedId}
    {readOnly}
    onclose={() => void cancelChoice()}
    onopen={(versionId: string) => void openSide(versionId)}
    oncreate={(tag: string, revisionId: string) =>
      void openSide(oncreate(tag, revisionId))}
    onlink={(docId: string, revisionId: string) =>
      void openSide(onlink(docId, revisionId))}
  />
{/if}

<Dialog
  bind:open={confirming}
  title={t("translation.review.confirm_title")}
  size="medium"
>
  {#if point}
    {@const next = pointName(original.languageTag, point)}
    <p class="question">
      {openedSource
        ? t("translation.review.confirm_text", {
            name: openedName,
            previous: pointName(original.languageTag, openedSource),
            next,
          })
        : t("translation.review.confirm_missing", { name: openedName, next })}
    </p>
  {/if}
  {#snippet footer()}
    <Button
      label={t("translation.dialog.cancel")}
      onclick={() => (confirming = false)}
    />
    <Button
      label={t("translation.review.mark")}
      variant="primary"
      onclick={() => void mark()}
    />
  {/snippet}
</Dialog>

<style>
  .view {
    display: flex;
    flex-direction: column;
    block-size: 100%;
    background: var(--color-bg);
    font-family: var(--font-ui);
  }

  .notice {
    flex: none;
    padding: var(--space-3) var(--space-4) 0;
  }

  .area {
    position: relative;
    flex: 1;
    min-block-size: 0;
    overflow: hidden;
  }

  .cell {
    position: absolute;
    inset-block: var(--pad);
    left: var(--left);
    width: var(--width);
  }

  /* Không dùng display: none, để vị trí cuộn của khung ẩn còn nguyên. */
  .cell.hidden {
    visibility: hidden;
  }

  .tabs {
    display: flex;
    flex: none;
    gap: var(--space-1);
    padding: var(--space-2) var(--space-4) 0;
  }

  .tabs button {
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: 0;
    border-block-end: var(--focus-ring-width) solid transparent;
    background: transparent;
    color: var(--color-text-muted);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  .tabs button[aria-selected="true"] {
    border-block-end-color: var(--color-accent);
    color: var(--color-text);
  }

  .tabs button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .review {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  .status {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
  }

  .chip {
    padding: 0 var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    color: var(--color-text);
  }

  .chip.warn {
    background: color-mix(in srgb, var(--color-warm) 14%, var(--color-paper));
  }

  .hint {
    margin: 0;
    color: var(--color-text-muted);
  }

  .question {
    margin: 0;
  }
</style>
