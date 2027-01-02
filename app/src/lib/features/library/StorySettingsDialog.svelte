<!-- Hộp «Cài đặt của Truyện» (phiếu P-G69; A0 `.a22ss`, A22 mục 3), mở từ ⋯ của trang Truyện. Mới có hai mục: kiểu
     ngoặc kép ghi ngay khi chọn; số của Chương đầu tiên xem trước rồi mới ghi, ghi xong thì hộp đóng để bấm được
     Hoàn tác. Nơi dùng gắn hộp khi mở và gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { MAX_FIRST_CHAPTER } from "../../bridge/story-settings";
  import { QUOTE_STYLES, type QuoteStyle } from "../../editor/auto-pair";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { StoryId } from "../../types/gen/StoryId";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { chapterRange, parseFirstChapter } from "./counts";
  import { turnFor, type WriteTurn } from "./draft-moves";
  import type { FirstChapterChange, LibraryAdapter } from "./library-adapter";

  interface Props {
    library: LibraryAdapter;
    storyId: StoryId;
    // Tên Truyện, đã có chữ thay khi chưa đặt tên.
    story: string;
    // Số Chương thuộc dãy chính, cho câu xem trước.
    mainChapters: number;
    // Đã gửi lượt đổi số, kể cả khi báo lỗi: số trên trang cần đọc lại.
    onrenumbered: () => void;
    // Hộp đã đóng hẳn và focus đã về nơi mở; `null` khi không đổi số.
    onclosed: (change: FirstChapterChange | null) => void;
  }

  const props: Props = $props();
  // Cố định cho cả đời hộp: lượt ghi có thể kết thúc sau khi trang đã sang Truyện khác.
  const { library, storyId, mainChapters, story } = untrack(() => ({
    ...props,
  }));

  let open = $state(true);
  let root: HTMLDivElement;
  let body = $state<HTMLDivElement>();
  let loading = $state(true);
  let loadError = $state.raw<unknown>(null);

  let quote = $state<QuoteStyle>("curly");
  let quoteError = $state.raw<unknown>(null);
  let quoteTurn: WriteTurn | null = null;
  // Các lượt chọn ghi lần lượt, lượt chọn sau cùng thắng.
  let quoteWrites: Promise<void> = Promise.resolve();

  // Số đang dùng, và số riêng đang đặt ở Truyện.
  let first = $state(1);
  let own: number | null = null;
  let typed = $state("");
  let sending = $state(false);
  let firstError = $state.raw<unknown>(null);
  let firstTurn: WriteTurn | null = null;
  let change: FirstChapterChange | null = null;

  const next = $derived(parseFirstChapter(typed));
  const invalid = $derived(typed.trim() !== "" && next === null);
  const changed = $derived(next !== null && next !== first);
  const preview = $derived.by(() => {
    if (next === null || !changed) return "";
    return mainChapters === 0
      ? t("library.settings.first_none", { number: next })
      : t("library.settings.first_change", {
          from: chapterRange(first, mainChapters),
          to: chapterRange(next, mainChapters),
        });
  });

  askAboutForm({
    open: () => open && !loading,
    dirty: () => retyped(typed, String(first)),
    sending: () => sending,
    discard: () => (open = false),
  });

  async function load(): Promise<void> {
    loading = true;
    loadError = null;
    try {
      const read = await library.readStorySettings(storyId);
      quote = read.quoteStyle.value;
      first = read.firstChapter.value;
      own = read.firstChapter.own;
      typed = String(first);
    } catch (received) {
      loadError = received;
    } finally {
      loading = false;
    }
    await tick();
    body?.querySelector<HTMLInputElement>("input:checked")?.focus();
  }
  void load();

  function chooseQuote(style: QuoteStyle): void {
    quote = style;
    quoteError = null;
    const turn = (quoteTurn = turnFor(quoteTurn, style));
    quoteWrites = quoteWrites.then(async () => {
      try {
        await library.setQuoteStyle(turn.opId, storyId, style);
        if (quoteTurn === turn) quoteTurn = null;
      } catch (received) {
        // Đã chọn kiểu khác sau đó thì lỗi của lượt này không còn đáng nói.
        if (quoteTurn !== turn) return;
        quoteError = received;
        if (!open) tellQuoteLost(style);
      }
    });
  }

  // Hộp đã đóng trước khi lượt ghi báo lỗi: không còn chỗ nào trong hộp để nói (phiếu P-C50).
  function tellQuoteLost(style: QuoteStyle): void {
    showToast({
      message: t("library.settings.quote_failed", { story }),
      viewLabel: t("ui.basic.error_state.retry"),
      onview: () => chooseQuote(style),
    });
  }

  async function submit(): Promise<void> {
    if (next === null || !changed || sending) return;
    const number = next;
    const before = own;
    firstTurn = turnFor(firstTurn, number);
    sending = true;
    firstError = null;
    try {
      await library.setFirstChapter(firstTurn.opId, storyId, number);
      change = { number, own: before };
      first = number;
      open = false;
    } catch (received) {
      firstError = received;
    } finally {
      sending = false;
      props.onrenumbered();
    }
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    void submit();
  }

  onMount(() => {
    // `Dialog` trả focus về nơi mở trong lượt xử lý `close`; chờ hết lượt đó rồi mới báo.
    let timer: ReturnType<typeof globalThis.setTimeout> | undefined;
    const onClose = () => {
      timer = globalThis.setTimeout(() => props.onclosed(change));
    };
    root.addEventListener("close", onClose, true);
    return () => {
      globalThis.clearTimeout(timer);
      root.removeEventListener("close", onClose, true);
    };
  });
</script>

<div bind:this={root}>
  <Dialog
    bind:open
    title={t("library.settings.title")}
    size="medium"
    busy={sending}
  >
    <div class="content" bind:this={body}>
      <p class="crumb">{props.story}</p>
      {#if loadError !== null}
        <ErrorState error={loadError} onretry={() => void load()} />
      {:else if loading}
        <LoadingState />
      {:else}
        <section aria-labelledby="story-settings-quote">
          <div class="text">
            <h3 id="story-settings-quote">{t("library.settings.quote")}</h3>
            <p>{t("library.settings.quote_text")}</p>
          </div>
          <SegmentedControl
            label={t("library.settings.quote")}
            options={QUOTE_STYLES.map((value) => ({
              value,
              label: t(`library.settings.quote_${value}`),
            }))}
            value={quote}
            onchange={chooseQuote}
          />
        </section>
        {#if quoteError !== null}
          <ErrorState error={quoteError} onretry={() => chooseQuote(quote)} />
        {/if}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="first" {onkeydown}>
          <div class="field">
            <TextField
              label={t("library.settings.first")}
              bind:value={typed}
              hint={t("library.settings.first_text")}
              error={invalid
                ? t("library.settings.first_invalid", {
                    max: MAX_FIRST_CHAPTER.toLocaleString("vi-VN"),
                  })
                : undefined}
            />
          </div>
          <p class="preview" role="status">{preview}</p>
          <Button
            label={t("library.settings.first_submit")}
            variant="primary"
            disabled={!changed}
            busy={sending}
            onclick={() => void submit()}
          />
        </div>
        {#if firstError !== null}
          <ErrorState error={firstError} onretry={() => void submit()} />
        {/if}
      {/if}
    </div>
  </Dialog>
</div>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  p,
  h3 {
    margin: 0;
  }

  .crumb,
  .text p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .crumb {
    overflow-wrap: anywhere;
  }

  section {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding-block-end: var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .text {
    flex: 1;
    min-inline-size: 0;
  }

  h3 {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    font-weight: var(--font-weight-strong);
  }

  .first {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .field {
    flex: 1 0 100%;
  }

  /* Giữ chỗ khi chưa có gì để xem trước, để nút không nhảy lúc đang gõ. */
  .preview {
    flex: 1;
    min-block-size: var(--line-height-body);
    font-weight: var(--font-weight-strong);
  }
</style>
