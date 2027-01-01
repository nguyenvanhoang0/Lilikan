<!--
  Thanh trạng thái (phiếu P-B76; A0 `.sb`, L3 §2, §3). Trạng thái lưu, lỗi sao lưu và sao lưu tạm dừng luôn hiện: không tắt được,
  không vào ⋯, và làm thanh đang ẩn hiện lại. Mọi giá trị và việc khi bấm nhận qua props.
-->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import {
    canShrink,
    foldedItems,
    itemText,
    itemTip,
    NAME_MIN,
    STATUS_ITEMS,
    visibleItems,
    type SaveState,
    type StatusItemId,
    type StatusSize,
    type StatusValues,
  } from "./status";
  import StatusItem from "./StatusItem.svelte";

  interface Props {
    save: SaveState;
    // Giờ của lần lưu gần nhất, đã định dạng.
    savedAt?: string;
    // Lưu lỗi mà app còn tự thử lại: giờ bắt đầu lỗi, đã định dạng.
    retryingSince?: string;
    // Lưu lỗi và đã thôi thử: nguyên nhân, đã dịch.
    cause?: string;
    values: StatusValues;
    enabled: ReadonlySet<StatusItemId>;
    size?: StatusSize;
    hidden?: boolean;
    backupError?: boolean;
    // Nơi lưu là thư mục kho và thư mục đó đang mất (P-E90).
    backupPaused?: boolean;
    // Kho chỉ đọc thì không thử lưu lại được.
    readOnly?: boolean;
    ontoggle: (id: StatusItemId) => void;
    onitem: (id: StatusItemId | "save") => void;
    // Mục có trong menu chọn; mục khác không hiện trên thanh.
    offered?: readonly StatusItemId[];
    // Mục bấm được; mục khác chỉ là chữ, để không có nút không làm gì.
    actions?: readonly (StatusItemId | "save")[];
    onretry: () => void;
    // Mở Cài đặt › Dữ liệu.
    onbackup: () => void;
    // Mở hộp nối lại thư mục kho tại chỗ.
    onpaused?: () => void;
    // Thanh vừa biến mất, hoặc hết nút lưu, khi đang giữ focus: nơi dùng đưa focus về vùng viết.
    onleave: () => void;
    // Tập trung (P-E87): thanh chỉ còn số tiếng, trạng thái lưu, lỗi sao lưu và nút thoát gọi hàm này.
    onexit?: () => void;
  }

  const ACTIONS = [...STATUS_ITEMS, "save"] as const;

  let {
    save,
    savedAt,
    retryingSince,
    cause,
    values,
    enabled,
    size = "medium",
    hidden = false,
    backupError = false,
    backupPaused = false,
    readOnly = false,
    ontoggle,
    onitem,
    offered = STATUS_ITEMS,
    actions = ACTIONS,
    onretry,
    onbackup,
    onpaused,
    onleave,
    onexit,
  }: Props = $props();

  let bar = $state<HTMLElement>();
  let saveBlock = $state<HTMLElement>();
  let message = $state<HTMLElement>();
  let more = $state<HTMLElement>();
  let fixed = $state<HTMLElement>();
  let folded = $state.raw<readonly StatusItemId[]>([]);
  // Mục mang tên dài: co được, cắt bằng «…» (phiếu P-F20).
  let long = $state.raw<readonly StatusItemId[]>([]);

  const visible = $derived(
    !hidden || save === "error" || backupError || backupPaused,
  );
  const items = $derived(
    onexit
      ? []
      : visibleItems(enabled, values).filter((id) => offered.includes(id)),
  );
  const overflow = $derived(items.filter((id) => folded.includes(id)));
  const saveText = $derived.by(() => {
    if (save === "saved" && values.writing && savedAt !== undefined)
      return t("resume.status.save.saved_at", { time: savedAt });
    if (save === "error" && retryingSince !== undefined)
      return t("resume.status.save.retrying", { time: retryingSince });
    if (save === "error" && cause !== undefined)
      return t("resume.status.save.error_cause", { cause });
    return t(`resume.status.save.${save}`);
  });

  const text = (id: StatusItemId): string => {
    const { key, params } = itemText(id, values);
    return t(key, params);
  };

  // Chú giải của Phiên bản nói về việc khi bấm; mục không bấm được thì chỉ nêu tên.
  const tip = (id: StatusItemId): string => {
    if (id === "version" && !actions.includes(id))
      return t("resume.status.name.version");
    const { key, params } = itemTip(id, values);
    return t(key, params);
  };

  const isSame = (left: readonly string[], right: readonly string[]) =>
    left.length === right.length && left.every((id, at) => id === right[at]);

  // Mục đã vào ⋯ vẫn nằm trong thanh (ẩn, không chiếm chỗ) nên đo được bề rộng thật của nó: nới chỗ chứa thì
  // mục trở lại đúng ngưỡng, không nhảy qua lại.
  function measure(): void {
    const view = bar?.ownerDocument.defaultView;
    if (!bar || !saveBlock || !more || !fixed || !view) return;
    const style = view.getComputedStyle(bar);
    const gap = Number.parseFloat(style.columnGap) || 0;
    const width = (node: Element) => node.getBoundingClientRect().width;
    // Câu lỗi lưu co được bằng dấu ba chấm; tính theo bề rộng đủ chữ để các mục khác nhường chỗ trước.
    const clipped = message ? message.scrollWidth - message.clientWidth : 0;
    const available =
      bar.clientWidth -
      Number.parseFloat(style.paddingInlineStart) -
      Number.parseFloat(style.paddingInlineEnd) -
      width(saveBlock) -
      clipped -
      width(fixed) -
      gap;
    // Tên đang bị cắt thì cộng lại phần khuất, để ngưỡng không đổi theo việc đang co hay không.
    const measured = Array.from(
      bar.querySelectorAll<HTMLElement>("[data-status-item]"),
      (node) => {
        const words = node.querySelector("[data-status-text]");
        const hidden = words ? words.scrollWidth - words.clientWidth : 0;
        return {
          id: node.dataset.statusItem as StatusItemId,
          width: width(node) + hidden,
        };
      },
    );
    const next = foldedItems(measured, gap, available, width(more));
    const fits = next.length === 0;
    const names = measured
      .filter((item) => canShrink(item.id, item.width))
      .map(({ id }) => id);
    if (!isSame(names, long)) long = names;
    // Đang mở ⋯ thì giữ nút tới khi menu đóng; `onfocusout` gọi lại hàm này lúc đó.
    if (fits && more.querySelector('[aria-expanded="true"]')) return;
    const returned = folded;
    const focused = more.contains(more.ownerDocument.activeElement);
    if (!isSame(next, folded)) folded = next;
    // Nút ⋯ đang giữ focus mà không cần nữa: chuyển sang mục đầu tiên vừa trở lại mà bấm được, không có thì về vùng
    // viết.
    if (fits && focused)
      void tick().then(() => {
        const buttons = Array.from(
          bar?.querySelectorAll<HTMLElement>("[data-status-item] button") ?? [],
        );
        const back = buttons.find((button) =>
          returned.some(
            (id) => button.closest(`[data-status-item="${id}"]`) !== null,
          ),
        );
        if (back ?? buttons[0]) (back ?? buttons[0])?.focus();
        else onleave();
      });
  }

  $effect(() => {
    // Danh sách mục đổi thì theo dõi lại; đổi chữ hay cỡ thì bề rộng từng phần đổi và bộ theo dõi tự báo.
    void items.length;
    const view = bar?.ownerDocument.defaultView;
    if (!bar || !view) return;
    const observer = new view.ResizeObserver(measure);
    observer.observe(bar);
    for (const child of bar.children) observer.observe(child);
    if (message) observer.observe(message);
    return () => observer.disconnect();
  });

  // Lưu được thì «Thử lại», hoặc cả thanh đang ẩn, biến mất cùng focus. Chạy trước khi DOM đổi để biết thanh có
  // đang giữ focus không, kể cả khi lần lưu lại xong trễ.
  $effect.pre(() => {
    void save;
    void visible;
    const doc = untrack(() => bar)?.ownerDocument;
    if (!doc || !untrack(() => bar)?.contains(doc.activeElement)) return;
    void tick().then(() => {
      if (doc.activeElement !== doc.body) return;
      const next = saveBlock?.querySelector("button");
      // Mục lưu chỉ là chữ thì thanh không còn chỗ giữ focus: trả về vùng viết để chữ gõ tiếp không mất (P-E70).
      if (bar && next) next.focus();
      else onleave();
    });
  });
</script>

{#if visible}
  <div
    class="bar {size}"
    role="group"
    aria-label={t("resume.status.label")}
    bind:this={bar}
    data-status-bar
  >
    {#if onexit}
      <div class="item" data-status-words>
        <StatusItem text={text("words")} tip={tip("words")} />
      </div>
    {/if}
    <div
      class="save"
      class:capped={onexit !== undefined}
      class:failed={save === "error"}
      bind:this={saveBlock}
      data-status-save
    >
      {#if save === "error"}
        <i aria-hidden="true"></i>
        <span class="message" role="alert" title={saveText} bind:this={message}>
          {saveText}
        </span>
        <button
          type="button"
          class="retry"
          disabled={readOnly}
          onclick={onretry}
        >
          {t("resume.status.save.retry")}
        </button>
      {:else}
        <StatusItem
          text={saveText}
          tip={t("resume.status.tip.save")}
          tone={save === "saved" ? "ok" : "warn"}
          dot
          onclick={actions.includes("save") ? () => onitem("save") : undefined}
        />
      {/if}
    </div>
    {#if onexit}
      <!-- Đứng ở nửa trái: thẻ việc nền và thẻ xuất thu nhỏ nằm bên phải, không che được. -->
      <button type="button" class="exit" onclick={onexit} data-focus-exit>
        {t("resume.status.focus_exit")}
      </button>
    {/if}
    {#each items as id (id)}
      <div
        class="item"
        class:out={folded.includes(id)}
        class:long={long.includes(id) && !folded.includes(id)}
        style:min-inline-size={long.includes(id) ? `${NAME_MIN}px` : undefined}
        class:end={id === "last_backup"}
        data-status-item={id}
      >
        <StatusItem
          text={text(id)}
          tip={tip(id)}
          tone={id === "review_queue" ? "warn" : "plain"}
          onclick={actions.includes(id) ? () => onitem(id) : undefined}
        />
      </div>
    {/each}
    <div
      class="menu"
      class:out={overflow.length === 0}
      bind:this={more}
      onfocusout={() => void tick().then(measure)}
      data-status-more
    >
      <MenuButton
        label={t("resume.status.more")}
        items={overflow.map((id) => ({
          id,
          label: text(id),
          // Mục không có việc để làm thì chỉ để đọc.
          disabled: !actions.includes(id),
        }))}
        onselect={(id: string) => onitem(id as StatusItemId)}
      >
        <span aria-hidden="true">⋯</span>
      </MenuButton>
    </div>
    <div class="fixed" bind:this={fixed}>
      {#if backupPaused}
        <div data-status-backup-paused>
          <StatusItem
            text={t("resume.status.backup_paused")}
            tip={t("resume.status.tip.backup_paused")}
            tone="warn"
            dot
            onclick={onpaused}
          />
        </div>
      {/if}
      {#if backupError}
        <div data-status-backup-error>
          <StatusItem
            text={t("resume.status.backup_error")}
            tip={t("resume.status.tip.last_backup")}
            tone="error"
            dot
            onclick={onbackup}
          />
        </div>
      {/if}
      <div class="menu" class:out={onexit !== undefined}>
        <MenuButton
          label={t("resume.status.choose")}
          items={offered.map((id) => ({
            id,
            label: t(`resume.status.name.${id}`),
            checked: enabled.has(id),
            disabled: readOnly,
          }))}
          onselect={(id: string) => ontoggle(id as StatusItemId)}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M4 7h10M18 7h2M4 17h2M10 17h10M16 5v4M8 15v4" />
          </svg>
        </MenuButton>
      </div>
    </div>
  </div>
{/if}

<style>
  .bar {
    position: relative;
    box-sizing: border-box;
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--border-width);
    min-inline-size: 0;
    padding: 0 var(--space-2);
    border-block-start: var(--border-width) solid var(--color-line);
    background: var(--color-chrome);
    color: var(--color-text-muted);
    font-family: var(--font-ui);
  }

  /* Vừa 34 px và Gọn 26 px, tính cả viền (L3 §2). */
  .medium {
    block-size: calc(var(--control-height) + 2 * var(--border-width));
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .compact {
    block-size: calc(var(--space-5) + 2 * var(--border-width));
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .save {
    display: flex;
    flex: none;
    align-items: center;
    color: var(--color-error);
  }

  /* Câu lỗi dài không đẩy nút thoát sang chỗ của thẻ việc nền. */
  .save.capped {
    max-inline-size: 45%;
  }

  .exit {
    flex: none;
    block-size: var(--space-5);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    text-decoration: underline;
    white-space: nowrap;
    cursor: pointer;
  }

  .exit:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  /* Chỉ câu lỗi dài mới được co. */
  .failed {
    flex: 0 1 auto;
    min-inline-size: 0;
  }

  .save i {
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    margin-inline: var(--space-1);
    background: currentColor;
  }

  .message {
    font-weight: var(--font-weight-strong);
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .retry {
    flex: none;
    block-size: var(--space-5);
    min-inline-size: var(--space-5);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    font-weight: var(--font-weight-strong);
    text-decoration: underline;
    white-space: nowrap;
    cursor: pointer;
  }

  .retry:hover:enabled {
    background: var(--color-error-bg);
  }

  .retry:disabled {
    color: var(--color-text-muted);
    text-decoration: none;
    cursor: default;
  }

  .retry:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .item,
  .menu,
  .fixed {
    display: flex;
    flex: none;
    align-items: center;
  }

  /* Nhường chỗ trước câu lỗi lưu dài. */
  .long {
    flex: 0 1000 auto;
  }

  .end,
  .fixed {
    margin-inline-start: auto;
  }

  .end:not(.out) ~ .fixed {
    margin-inline-start: 0;
  }

  .out {
    position: absolute;
    inset-inline-start: 0;
    visibility: hidden;
  }

  /* Nút menu vừa lòng thanh: cao 24 px, không viền. */
  .menu > :global(button) {
    block-size: var(--space-5);
    min-inline-size: var(--space-5);
    padding: 0 var(--space-1);
    border: 0;
    background: transparent;
    color: inherit;
  }

  .menu > :global(button:hover) {
    background: var(--color-selected);
    color: var(--color-text);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
  }
</style>
