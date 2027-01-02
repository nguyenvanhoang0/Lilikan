<!-- Lệnh của khung chỉ đọc đang mở một bản cũ (phiếu P-F46): so với bản đang viết, và viết bản mới chép từ đúng mốc này. Đọc và
     so sánh không ghi gì vào bản đang đọc. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import Button from "../../ui/basic/Button.svelte";
  import { iconTip } from "../../ui/overlay/icon-tip.svelte";
  import { studioContext } from "../../workspace/studio-context";
  import CreateVersionDialog from "./CreateVersionDialog.svelte";
  import { liveVersions } from "./live-versions.svelte";
  import type { OpenedRow } from "./return-focus";
  import { nextVersionNo, versionOf } from "./version-book";

  interface Props {
    target: DocTarget;
    revisionId: string;
    name: string;
    opener: OpenedRow;
  }

  let { target, revisionId, name, opener }: Props = $props();

  const studio = studioContext();
  const book = liveVersions();
  const list = $derived(book.listOf(target));
  const version = $derived(list && versionOf(list, opener.versionId));
  const gone = $derived(book.gone.has(revisionId));
  const writable = $derived(!book.writing && book.canWrite(target) && !gone);
  const reason = $derived(
    writable || book.writing || gone ? "" : t("versions.mark.cannot_write"),
  );
  let creating = $state(false);
  // Hộp chỉ dựng từ lần bấm đầu, để tên mốc không nằm thêm một chỗ trong khung.
  let asked = $state(false);

  function ask(): void {
    asked = true;
    creating = true;
  }
</script>

{#if list && version}
  <div class="commands">
    <Button
      label={t("versions.mark.compare")}
      disabled={gone || list.working_revision_id === revisionId}
      onclick={() =>
        void book.compareMark(target, { revisionId, name, opener })}
    />
    <!-- Lý do chỉ ở chú giải: dải trên đầu trang đã nói kho chỉ đọc, thêm một dòng ở đây là bớt một dòng bài. -->
    <span role="group" {@attach reason ? iconTip(reason) : undefined}>
      <Button
        label={t("versions.mark.create")}
        disabled={!writable}
        onclick={ask}
      />
    </span>
  </div>
  {#if asked}
    <CreateVersionDialog
      bind:open={creating}
      readOnly={!writable}
      docTitle={studio.homeOf(target).place?.title ?? ""}
      source={version}
      sourceWorking={false}
      markName={name}
      nextNumber={nextVersionNo(list)}
      oncreate={(label: string | null, kept?: string | null) =>
        void book.create(target, label, kept, {
          revisionId,
          versionId: opener.versionId,
        })}
    />
  {/if}
{/if}

<style>
  .commands {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-3);
  }

  /* Cùng cỡ với lệnh ở cột Phiên bản, để hai lệnh chung một dòng ở khung Phụ hẹp. */
  .commands :global(button) {
    padding-inline: var(--space-2);
  }

  /* Nút tắt nuốt sự kiện chuột, nên chú giải không hiện. */
  span :global(button:disabled) {
    pointer-events: none;
  }
</style>
