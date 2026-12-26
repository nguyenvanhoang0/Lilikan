<!-- Thẻ Viết tiếp (phiếu P-B76; A24 §5 `.vt-card`): chỗ đang viết lần trước trên máy này và một nút chính. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    story: string;
    // Vắng khi máy này chưa có điểm.
    point: {
      readonly chapterNo: number;
      readonly chapterTitle: string;
      readonly version: string;
      readonly isMain: boolean;
      readonly paragraph: number;
      readonly savedAt: string;
    } | null;
    onresume: () => void;
  }

  let { story, point, onresume }: Props = $props();
</script>

<section class="card" aria-label={t("resume.card.kicker")} data-resume-card>
  <div class="text">
    <span class="kicker">{t("resume.card.kicker")}</span>
    {#if point}
      <strong>
        {t("resume.card.place", {
          story,
          no: point.chapterNo,
          chapter: point.chapterTitle,
          version: t(
            point.isMain ? "resume.version.main" : "resume.version.draft",
          ),
          paragraph: point.paragraph,
        })}
      </strong>
      <small>
        {t("resume.card.detail", {
          version: point.version,
          time: point.savedAt,
        })}
      </small>
    {:else}
      <strong>{t("resume.card.none")}</strong>
    {/if}
  </div>
  <Button
    variant="primary"
    label={point
      ? t("resume.card.resume")
      : t("resume.card.open_main", { story })}
    onclick={onresume}
  />
</section>

<style>
  .card {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    box-sizing: border-box;
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .kicker {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: 0.04em;
    line-height: var(--line-height-label);
    text-transform: uppercase;
  }

  strong {
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
