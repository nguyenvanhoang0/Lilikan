<!-- Xuất một Truyện thành tệp gói để mở lại bằng Lilikan (phiếu P-A90), nằm dưới biểu mẫu Xuất Markdown và dùng chung
     Truyện đang chọn. B4 chưa vẽ khối này. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    // Tên Truyện đang chọn; trống khi kho chưa có Truyện nào, biểu mẫu phía trên đã nói điều đó.
    story: string | null;
    onexport: () => void;
  }

  let { story, onexport }: Props = $props();

  const id = $props.id();
  let slot: HTMLElement;

  export function focus(): void {
    slot.querySelector("button")?.focus();
  }
</script>

<section aria-labelledby={`${id}-title`}>
  <h2 id={`${id}-title`}>{t("transfer.package.title")}</h2>
  <p>{t("transfer.package.lead")}</p>
  <div class="row">
    <span class="label">{t("transfer.export.story")}</span>
    <span class="story">{story}</span>
    <span bind:this={slot}>
      <Button
        label={t("transfer.package.submit")}
        disabled={story === null}
        onclick={onexport}
      />
    </span>
  </div>
  <p class="note">{t("transfer.package.note")}</p>
</section>

<style>
  /* Cùng khung với `Pane`. */
  section {
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: calc(var(--space-6) * 20);
    margin-block-start: var(--space-4);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  h2 {
    margin: 0 0 var(--space-1);
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  p {
    margin: 0;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-block: var(--space-3);
  }

  .label {
    flex: 0 0 calc(var(--space-6) * 4);
    color: var(--color-text-muted);
  }

  .story {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .note {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  @media (width < 840px) {
    .label {
      flex-basis: 100%;
    }
  }
</style>
