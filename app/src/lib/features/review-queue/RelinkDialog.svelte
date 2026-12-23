<!-- Gắn lại một đoạn đã mất chỗ gắn (phiếu P-B81; A20 mục 3): đoạn cũ bên trái, bản đang làm việc bên phải.
     Không tự chọn đoạn gần nhất. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import type { RelinkResult, RelinkTarget } from "./queue";

  interface Props {
    target: RelinkTarget;
    readOnly: boolean;
    onsave: (paragraphId: string) => RelinkResult;
    // Hộp đã đóng hẳn và focus đã về nơi mở. Có lưu thì kèm câu báo.
    onclosed: (saved: string | null) => void;
  }

  let { target, readOnly, onsave, onclosed }: Props = $props();

  const id = $props.id();
  let open = $state(true);
  let chosen = $state("");
  let changed = $state(false);
  let saved: string | null = null;
  let root: HTMLDivElement;
  let cancelSlot = $state<HTMLElement>();

  async function save() {
    // Hộp đang đóng thì lần bấm thứ hai của một cú bấm đúp không lưu lại.
    if (!open || readOnly || chosen === "") return;
    const number =
      target.paragraphs.findIndex(
        ({ paragraph_id }) => paragraph_id === chosen,
      ) + 1;
    if (onsave(chosen) === "para_changed") {
      const position = chosen;
      changed = true;
      chosen = "";
      // Nút lưu vừa mờ đi: đưa focus về đoạn vừa chọn để xem lại.
      await tick();
      root
        .querySelector<HTMLElement>(`input[value="${CSS.escape(position)}"]`)
        ?.focus();
      return;
    }
    saved = t("review_queue.toast.relinked", {
      name: target.name,
      chapter: target.chapter,
      number,
    });
    open = false;
  }

  onMount(() => {
    void tick().then(() => cancelSlot?.querySelector("button")?.focus());
    // `Dialog` trả focus về nơi mở trong lượt xử lý `close`; chờ hết lượt đó rồi mới báo.
    const onClose = () => globalThis.setTimeout(() => onclosed(saved));
    root.addEventListener("close", onClose, true);
    return () => root.removeEventListener("close", onClose, true);
  });
</script>

<div bind:this={root}>
  <Dialog
    bind:open
    title={t("review_queue.relink.title", { name: target.name })}
    size="wide"
  >
    <div class="content">
      <p class="crumb">{t("review_queue.relink.crumb")}</p>
      <div class="panes">
        <!-- Khung cuộn được nên phải nhận focus để cuộn bằng bàn phím. -->
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <section
          class="pane"
          aria-labelledby={`${id}-origin`}
          tabindex="0"
          data-pane="origin"
        >
          <h3 id={`${id}-origin`}>
            {t("review_queue.relink.origin", { label: target.origin_label })}
          </h3>
          <blockquote>«{target.origin_text}»</blockquote>
          <p class="note">{t("review_queue.relink.deleted")}</p>
        </section>
        <!-- Chỉ đọc thì không còn ô chọn nào nhận focus để cuộn khung này. -->
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <section
          class="pane"
          aria-labelledby={`${id}-current`}
          tabindex={readOnly ? 0 : undefined}
          data-pane="current"
        >
          <h3 id={`${id}-current`}>
            {t("review_queue.relink.current", { chapter: target.chapter })}
          </h3>
          <div role="radiogroup" aria-label={t("review_queue.relink.choose")}>
            {#each target.paragraphs as { paragraph_id, text }, index (paragraph_id)}
              <label>
                <input
                  type="radio"
                  name={`${id}-paragraph`}
                  value={paragraph_id}
                  disabled={readOnly}
                  bind:group={chosen}
                  onchange={() => (changed = false)}
                />
                <small>
                  {t("review_queue.relink.paragraph", { number: index + 1 })}
                </small>
                <span class="text">{text}</span>
              </label>
            {/each}
          </div>
          <p class="note">{t("review_queue.relink.hint")}</p>
        </section>
      </div>
      {#if changed}
        <p class="error" role="alert">{t("review_queue.relink.changed")}</p>
      {/if}
    </div>
    {#snippet footer()}
      <span bind:this={cancelSlot}>
        <Button
          label={t("review_queue.relink.cancel")}
          onclick={() => (open = false)}
        />
      </span>
      <Button
        label={t("review_queue.relink.save")}
        variant="primary"
        disabled={readOnly || chosen === ""}
        onclick={save}
      />
    {/snippet}
  </Dialog>
</div>

<style>
  .content {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-3);
    min-block-size: 0;
  }

  .crumb,
  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* `.ga` của A20: hai khung 1 : 1,25. */
  .panes {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.25fr);
    grid-template-rows: minmax(0, 1fr);
    gap: var(--space-3);
    min-block-size: 0;
  }

  .pane {
    overflow: auto;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-bg);
  }

  .pane:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  h3 {
    margin: 0 0 var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
  }

  blockquote {
    margin: 0 0 var(--space-2);
    font-family: var(--font-writing);
    font-size: var(--font-size-heading);
    line-height: 1.65;
  }

  label {
    position: relative;
    display: block;
    margin-block-end: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    cursor: pointer;
  }

  label:has(input:checked) {
    border-color: var(--color-accent);
    outline: var(--border-width) solid var(--color-accent);
    background: var(--color-selected);
  }

  label:has(input:focus-visible) {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  label:has(input:disabled) {
    cursor: default;
  }

  /* Cả thẻ là đích bấm; ô chọn thật phủ kín thẻ và trong suốt như bản sao. */
  input {
    position: absolute;
    inset: 0;
    inline-size: 100%;
    block-size: 100%;
    margin: 0;
    opacity: 0;
    cursor: inherit;
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .text {
    font-family: var(--font-writing);
    font-size: var(--font-size-body);
    line-height: 1.55;
  }

  .error {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-error) 30%, transparent);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
