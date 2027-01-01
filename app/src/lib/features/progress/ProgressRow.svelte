<!-- Một hàng của ba danh sách ở trang Tiến độ (phiếu P-B73; A26 `.tr4.p`). Nút của hàng mở phần chi tiết ngay
     dưới hàng, hoặc chạy thẳng việc của hàng khi không có chi tiết. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { openLink } from "../../editor/open-link";
  import Button from "../../ui/basic/Button.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { RowView } from "./rows";

  interface Props {
    row: RowView;
    open: boolean;
    ontoggle: () => void;
    // Việc chính của hàng: nút trong chi tiết, hoặc nút của hàng khi không có chi tiết.
    onaction: () => void;
    oncommand: (id: string) => void;
    // Nút ở dấu «Chưa ghi được».
    onfailed: () => void;
  }

  let { row, open, ontoggle, onaction, oncommand, onfailed }: Props = $props();

  let linkFailed = $state(false);

  // Trong ứng dụng, liên kết phải ra trình duyệt mặc định chứ không thay trang đang mở.
  function follow(event: MouseEvent, link: string): void {
    event.preventDefault();
    linkFailed = false;
    openLink(link).catch(() => (linkFailed = true));
  }

  let actionSlot: HTMLSpanElement;
  let detailBox = $state<HTMLDivElement>();

  // Nút của hàng, nơi focus về khi phần chi tiết đóng.
  export function focusAction(): void {
    actionSlot.querySelector("button")?.focus();
  }

  async function toggle(): Promise<void> {
    if (!row.detail) {
      onaction();
      return;
    }
    const opening = !open;
    ontoggle();
    await tick();
    if (opening) detailBox?.focus();
  }

  async function back(): Promise<void> {
    ontoggle();
    await tick();
    focusAction();
  }
</script>

<li class:open>
  <div class="name">
    <b title={row.name}>{row.name}</b>
    <small>{row.sub}</small>
  </div>
  <span class="place">{row.place}</span>
  <span class="state">
    {#if row.label}
      <span class="pill {row.tone}">{row.label}</span>
    {/if}
    {#if row.mark}
      <span class="pill accent">{row.mark}</span>
    {/if}
    {#if row.pending}
      <span class="pending">{t("progress.pending")}</span>
    {/if}
    {#if row.failed}
      <span class="failed">{t("progress.not_saved")}</span>
      <Button label={row.failed} onclick={onfailed} />
    {/if}
  </span>
  <span class="actions">
    <span bind:this={actionSlot}>
      <Button
        label={row.action}
        disabled={row.actionDisabled}
        onclick={() => void toggle()}
      />
    </span>
    {#if row.menu.length > 0}
      <MenuButton
        items={row.menu}
        label={t("progress.more", { name: row.name })}
        onselect={oncommand}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M6 12h.01M12 12h.01M18 12h.01" />
        </svg>
      </MenuButton>
    {/if}
  </span>
  {#if open && row.detail}
    <div
      class="detail"
      role="group"
      aria-label={row.detail.crumb}
      tabindex="-1"
      bind:this={detailBox}
    >
      <p class="crumb">{row.detail.crumb}</p>
      {#each row.detail.lines as line, index (index)}
        <p>{line}</p>
      {/each}
      {#if row.detail.link}
        {@const link = row.detail.link}
        <p>
          {t("progress.detail.link_label")}
          <a href={link} onclick={(event) => follow(event, link)}>{link}</a>
        </p>
        {#if linkFailed}<p role="alert">{t("progress.link_failed")}</p>{/if}
      {/if}
      <div class="detail-actions">
        <Button label={t("progress.back")} onclick={() => void back()} />
        {#if row.detail.action}
          <Button
            label={row.detail.action}
            disabled={row.detail.disabled}
            onclick={onaction}
          />
        {/if}
      </div>
    </div>
  {/if}
</li>

<style>
  /* Cột của A26 `.tr4.p`, khai báo ở `ProgressPage`; hàng cao ít nhất 52 px (48 + 4). */
  li {
    display: grid;
    grid-template-columns: var(--progress-columns);
    align-items: center;
    gap: var(--space-1) var(--space-3);
    min-block-size: calc(var(--space-7) + var(--space-1));
    padding: var(--space-1) var(--space-3);
    box-sizing: border-box;
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  li.open {
    background: var(--color-selected);
  }

  .name {
    min-inline-size: 0;
  }

  b,
  small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  small,
  .place,
  .pending {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .place {
    overflow-wrap: anywhere;
  }

  .state {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    min-inline-size: 0;
  }

  .pill {
    padding: var(--focus-ring-width) var(--space-2);
    border-radius: var(--radius-pill);
    background: color-mix(in srgb, var(--color-text) 8%, var(--color-paper));
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .accent {
    background: var(--color-selected);
    color: var(--color-accent);
  }

  li.open .pill {
    background: var(--color-paper);
  }

  .warm {
    /* 6%: chữ nhỏ trên Giấy ấm đạt 4,5 : 1. */
    background: color-mix(in srgb, var(--color-warm) 6%, var(--color-paper));
    color: var(--color-warm);
  }

  .muted {
    color: var(--color-text-muted);
  }

  .failed {
    color: var(--color-error);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  a {
    color: var(--color-accent);
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-1);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 3;
    stroke-linecap: round;
  }

  .detail {
    grid-column: 1 / -1;
    margin-block: var(--space-1) var(--space-2);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .detail:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  p {
    margin: 0 0 var(--space-2);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .detail-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
