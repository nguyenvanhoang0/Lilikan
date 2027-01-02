<!-- Bước «Đã phục hồi»: phần viết sau bản sao lưu cả kho, đã lấy gì và chưa lấy được gì (phiếu P-G72, ca 2, 5, 5b). -->
<script lang="ts">
  import type { LaterOutcome } from "../../bridge/backup-commands";
  import { t } from "../../i18n/translate";
  import { backupDate } from "./backup-text";
  import { laterName, skippedReason, takenParts } from "./later-writing";

  interface Props {
    later: LaterOutcome;
    // Kho vừa thay đã là kho đang mở: không phải mở kho mới trước khi Nhập gói.
    replaced: boolean;
  }

  let { later, replaced }: Props = $props();
  const older = $derived(later.merged.filter(({ fell_back }) => fell_back));
</script>

{#if later.merged.length > 0}
  <p data-later-taken>
    {t("settings.restore.later.taken", { parts: takenParts(later.merged) })}
  </p>
{/if}
{#if older.length > 0 || later.skipped.length > 0}
  <ul data-later-problems>
    {#each later.skipped as part (part.scope)}
      <li>
        {t("settings.restore.later.skipped", {
          name: laterName(part),
          reason: skippedReason(part),
        })}
      </li>
    {/each}
    {#each older as part (part.scope)}
      <li>
        {t("settings.restore.later.fell_back", {
          name: laterName(part),
          date: backupDate(part.created_utc_ms),
        })}
      </li>
    {/each}
  </ul>
{/if}
{#if later.skipped.length > 0}
  <p>
    {t(
      replaced
        ? "settings.restore.later.import_open"
        : "settings.restore.later.import_new",
    )}
  </p>
{/if}

<style>
  p {
    margin: 0 0 var(--space-3);
  }
  ul {
    display: grid;
    gap: var(--space-2);
    margin: 0 0 var(--space-3);
    padding-inline-start: var(--space-4);
    overflow-wrap: anywhere;
  }
</style>
