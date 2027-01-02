<!-- Thân trang đọc của một mục ở trang Tiến độ (phiếu P-F57; A26 `.ls-pb`): câu nói rõ, rồi bản, nơi và liên kết. -->
<script lang="ts">
  import { openLink } from "../../editor/open-link";
  import { t } from "../../i18n/translate";
  import type { RowView } from "./rows";

  let { row }: { row: RowView } = $props();

  let linkFailed = $state(false);

  // Trong ứng dụng, liên kết phải ra trình duyệt mặc định chứ không thay trang đang mở.
  function follow(event: MouseEvent, link: string): void {
    event.preventDefault();
    linkFailed = false;
    openLink(link).catch(() => (linkFailed = true));
  }
</script>

{#each row.lines as line (line)}
  <p>{line}</p>
{/each}
<dl>
  <div>
    <dt>{t("progress.field.version")}</dt>
    <dd>{row.version}</dd>
  </div>
  <div>
    <dt>{t("progress.field.place")}</dt>
    <dd>{row.place}</dd>
  </div>
  {#if row.link}
    {@const link = row.link}
    <div>
      <dt>{t("progress.field.link")}</dt>
      <dd>
        <a href={link} onclick={(event) => follow(event, link)}>{link}</a>
        {#if linkFailed}<p role="alert">{t("progress.link_failed")}</p>{/if}
      </dd>
    </div>
  {/if}
</dl>

<style>
  p {
    margin: 0 0 var(--space-3);
    color: var(--color-text-soft);
    overflow-wrap: anywhere;
  }

  /* `.ls-f`: nhãn 130 px, bên phải là giá trị. */
  dl {
    margin: var(--space-5) 0 0;
    border-block-start: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  dl div {
    display: grid;
    grid-template-columns: calc(var(--space-6) * 4) minmax(0, 1fr);
    gap: var(--space-3);
    padding-block: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  dt {
    color: var(--color-text-muted);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  dd p {
    margin: var(--space-1) 0 0;
  }

  a {
    color: var(--color-accent);
  }
</style>
