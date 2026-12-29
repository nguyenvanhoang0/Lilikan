<!-- Một việc của Cần xử lý, kèm phần hướng dẫn mở ngay dưới hàng (phiếu P-B81; A26 `.tr4`, `.dest`). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import {
    commandsFor,
    mayBeIntended,
    type ReviewCommand,
    type ReviewItem,
  } from "./queue";

  interface Props {
    item: Pick<
      ReviewItem,
      | "state"
      | "item_id"
      | "title"
      | "subject"
      | "source_label"
      | "need"
      | "source_part"
      | "action"
      | "place"
      | "guide"
    >;
    live?: boolean;
    pending?: boolean;
    // Phần hướng dẫn đang mở.
    current: boolean;
    readOnly: boolean;
    onfollow: () => void;
    onleave?: () => void;
    onconfirm?: () => void;
    oncommand: (command: ReviewCommand) => void;
  }

  let {
    item,
    live = false,
    pending = false,
    current,
    readOnly,
    onfollow,
    onleave,
    onconfirm,
    oncommand,
  }: Props = $props();

  const commands = $derived(
    commandsFor(item.state).map((id) => ({
      id,
      label: t(
        live && id === "close" && item.state === "open"
          ? "review_queue.command.done"
          : !live && id === "dismiss" && mayBeIntended(item.source_part)
            ? "review_queue.command.dismiss_intended"
            : `review_queue.command.${id}`,
      ),
      disabled: readOnly || pending,
    })),
  );
  const stateLabel = $derived(
    item.state === "open"
      ? t(`review_queue.need.${item.need}`)
      : t(`review_queue.state.${item.state}`),
  );
</script>

<li class={item.state} class:current data-item-id={item.item_id}>
  <span class="name">
    <b title={item.title}>{item.title}</b>
    <small title={item.subject}>{item.subject}</small>
  </span>
  <span class="source">{item.source_label}</span>
  <span><span class="pill" data-state-label>{stateLabel}</span></span>
  <span class="actions">
    {#if item.action}<span data-follow>
        <Button label={item.action} disabled={pending} onclick={onfollow} />
      </span>{/if}
    <MenuButton
      items={commands}
      label={t("review_queue.command.more", {
        title:
          live && item.subject
            ? t("review_queue.row.named", {
                title: item.title,
                name: item.subject,
              })
            : item.title,
      })}
      onselect={(id: string) => oncommand(id as ReviewCommand)}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M5 12h.01M12 12h.01M19 12h.01" />
      </svg>
    </MenuButton>
  </span>
  {#if current && onleave && onconfirm}
    <div class="guide" data-guide>
      <p class="crumb">{item.place}</p>
      <p>{item.guide}</p>
      <div class="buttons">
        <Button label={t("review_queue.guide.back")} onclick={onleave} />
        {#if item.state === "open"}
          <Button
            label={t(`review_queue.confirm.${item.need}`)}
            variant="primary"
            disabled={readOnly}
            onclick={onconfirm}
          />
        {/if}
      </div>
    </div>
  {/if}
</li>

<style>
  li {
    display: grid;
    grid-template-columns: var(--review-columns);
    align-items: center;
    gap: var(--space-1) var(--space-3);
    box-sizing: border-box;
    min-block-size: calc(var(--space-7) + var(--space-1));
    padding: var(--space-1) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-body);
  }

  .current {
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

  li:not(.open) b {
    color: var(--color-text-muted);
    font-weight: var(--font-weight-medium);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .source {
    min-inline-size: 0;
    overflow-wrap: anywhere;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .pill {
    display: inline-flex;
    align-items: center;
    min-block-size: calc(var(--space-5) - var(--space-1) / 2);
    padding-inline: var(--space-2);
    border-radius: var(--radius-pill);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
    color: var(--color-warm);
    font-size: var(--font-size-label);
    white-space: nowrap;
  }

  .done .pill {
    background: var(--color-selected);
    color: var(--color-accent);
  }

  .dismissed .pill {
    background: var(--color-selected);
    color: var(--color-text-muted);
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
    stroke-width: 2.6;
    stroke-linecap: round;
  }

  .guide {
    grid-column: 1 / -1;
    margin-block-end: var(--space-1);
    padding: var(--space-2) var(--space-4);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .guide p {
    margin: 0 0 var(--space-1);
  }

  .guide .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
