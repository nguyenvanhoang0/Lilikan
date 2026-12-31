<!-- Thẻ Viết tiếp (phiếu P-B76; A24 §5 `.vt-card`): chỗ đang viết lần trước trên máy này và một nút chính. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";

  import { placeMessage, type CardPlace } from "./resume";

  interface Props {
    story: string;
    // Vắng khi máy này chưa có điểm.
    point: {
      readonly place: CardPlace;
      readonly version: string;
      // Giờ lưu của điểm, đã định dạng; vắng khi không tra được.
      readonly savedAt?: string;
      // Đích lấy ở khung chính thay cho điểm đã lưu: máy chưa có điểm, hoặc điểm có mà không mở được nữa.
      readonly standIn?: "no_point" | "lost_point";
    } | null;
    // Không còn gì để viết tiếp vì chỗ viết lần trước đã vào Lưu trữ (phiếu P-F20, ca 8b); tên trống khi chưa đọc được.
    archived?: { readonly name: string | null } | null;
    busy?: boolean;
    onresume: () => void;
    onarchive?: () => void;
  }

  let {
    story,
    point,
    archived = null,
    busy = false,
    onresume,
    onarchive,
  }: Props = $props();
  const place = $derived(point && placeMessage(point.place));
</script>

<section class="card" aria-label={t("resume.card.kicker")} data-resume-card>
  <div class="text">
    <span class="kicker">{t("resume.card.kicker")}</span>
    {#if point && place}
      <strong>{t(place.key, place.params)}</strong>
      <small>
        {#if point.standIn}
          {t(`resume.card.${point.standIn}`)}
        {:else if point.savedAt === undefined}
          {t("resume.card.detail_untimed", { version: point.version })}
        {:else}
          {t("resume.card.detail", {
            version: point.version,
            time: point.savedAt,
          })}
        {/if}
      </small>
    {:else if archived}
      <strong>
        {archived.name === null
          ? t("resume.card.archived_unnamed")
          : t("resume.card.archived", { name: archived.name })}
      </strong>
    {:else}
      <strong>{t("resume.card.none")}</strong>
    {/if}
  </div>
  {#if archived && !point}
    <Button label={t("resume.notice.view_archive")} onclick={onarchive} />
  {:else}
    <Button
      variant="primary"
      label={point
        ? t("resume.card.resume")
        : t("resume.card.open_main", { story })}
      {busy}
      onclick={onresume}
    />
  {/if}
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
