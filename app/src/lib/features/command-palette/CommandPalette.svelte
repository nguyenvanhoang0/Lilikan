<!-- Khung chung của Bảng lệnh và Mở nhanh (phiếu P-B83; A24 mục 1, `.pal`). Nhận dữ liệu và hàm xử lý qua props.
     Dựng khi mở, gỡ khi đóng: lúc đóng tự trả focus và vùng chọn về chỗ cũ. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { writeBlock, type PaletteCommand } from "./commands";
  import { chapterLabel, rowText } from "./labels";
  import {
    buildIndex,
    parseQuery,
    searchPalette,
    stepRow,
    type PaletteItem,
    type PaletteMode,
    type PaletteRow,
    type PaletteSource,
  } from "./palette";
  import { restoreSelection, saveSelection } from "./selection";

  interface WikiState {
    readonly loading: boolean;
    readonly error: unknown;
    readonly off: boolean;
    readonly onretry?: () => void;
  }

  interface Props {
    mode: PaletteMode;
    source: PaletteSource;
    loading?: boolean;
    // Lệnh ghi không chạy được thì mờ đi và có lý do.
    readOnly?: boolean;
    paneEditable?: boolean;
    focusEditable?: boolean;
    // Hồ sơ Wiki đọc riêng: đang đọc, lỗi hay tắt đều không chặn Chương và lệnh (phiếu P-F15).
    wiki?: WikiState;
    // Lỗi đọc danh sách; phần đã đọc được và lệnh vẫn dùng được.
    error?: unknown;
    onretry?: () => void;
    initialQuery?: string;
    // Gọi sau khi khung đã đóng và focus đã về chỗ cũ.
    onopen: (item: PaletteItem) => void;
    // Ctrl+Enter: mở ở khung phụ (P-E84). Không có thì Ctrl+Enter như Enter và không có dòng gợi ý.
    onopenbeside?: (item: PaletteItem) => void;
    onrun: (command: PaletteCommand) => void;
    onclose: () => void;
  }

  let {
    mode,
    source,
    loading = false,
    readOnly = false,
    paneEditable = true,
    focusEditable = true,
    wiki = { loading: false, error: null, off: false },
    error = null,
    onretry,
    initialQuery = "",
    onopen,
    onopenbeside,
    onrun,
    onclose,
  }: Props = $props();

  const id = $props.id();

  const ICONS: Record<PaletteRow["kind"], string> = {
    command: "M4 6h16M7 12h10M10 18h4",
    chapter: "M7 3h7l5 5v13H7V3ZM14 3v5h5M10 13h6M10 17h6",
    doc: "M7 3h7l5 5v13H7V3ZM14 3v5h5M10 13h6M10 17h6",
    resume: "M7 3h7l5 5v13H7V3ZM14 3v5h5M10 13h6M10 17h6",
    profile: "M12 12a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7ZM5 20a7 7 0 0 1 14 0",
    tag: "M3 12V4h8l10 10-8 8L3 12ZM7.5 8h.01",
  };

  let dialog = $state<HTMLDialogElement>();
  let input = $state<HTMLInputElement>();
  let results = $state<HTMLElement>();
  let anchor = $state<HTMLElement>();

  let query = $state(untrack(() => initialQuery));
  let active = $state(0);
  let enterWaiting = $state<"open" | "beside" | null>(null);

  const index = $derived(buildIndex(source, chapterLabel));
  const parsed = $derived(parseQuery(mode, query));
  const listsDocs = $derived(
    parsed.scope === "all" || parsed.scope === "quick",
  );
  // Hồ sơ đứng sau Chương nên ở phạm vi chung chờ Chương hiện trước, để dòng đang chọn không bị đẩy xuống.
  const docsPending = $derived(loading && listsDocs);
  const listsProfiles = $derived(
    parsed.scope === "profile" ||
      (parsed.scope === "all" && parsed.text !== "" && !docsPending),
  );
  const pending = $derived(docsPending || (listsProfiles && wiki.loading));
  const failure = $derived(
    listsDocs ? error : listsProfiles ? wiki.error : null,
  );
  // Một trong hai danh sách đọc lỗi thì chưa biết có kết quả hay không.
  const unread = $derived(
    failure !== null || (listsProfiles && wiki.error !== null),
  );
  // Lệnh có sẵn nên dùng được ngay; còn lại chờ đọc xong.
  const groups = $derived(
    searchPalette(index, parsed).filter(
      ({ code }) => code === "command" || !docsPending,
    ),
  );
  const rows = $derived(groups.flatMap((group) => group.rows));
  // Vị trí dòng đầu của từng nhóm trong danh sách phẳng mà mũi tên đi qua.
  const starts = $derived(
    groups.map((_, position) =>
      groups
        .slice(0, position)
        .reduce((count, group) => count + group.rows.length, 0),
    ),
  );
  const nothingToOpen = $derived(
    parsed.scope === "quick" &&
      source.chapters.length === 0 &&
      source.docs.length === 0,
  );

  const label = $derived(t(`command_palette.title.${mode}`));
  const foot = $derived.by(() => {
    return mode === "quick" && onopenbeside
      ? t("command_palette.foot_beside")
      : t("command_palette.foot");
  });

  // Bộ gõ sửa dấu của cùng một chữ («sau» → «sáu») không đổi tập kết quả, chỉ có thể đổi thứ tự lệnh: dòng tác giả đã
  // chọn phải đứng yên, còn chưa chọn thì vẫn là dòng đầu.
  let picked: PaletteRow | undefined;
  const searchKey = $derived(`${mode}/${parsed.scope}/${parsed.text}`);
  $effect.pre(() => {
    void searchKey;
    untrack(() => {
      active = 0;
      picked = undefined;
      if (results) results.scrollTop = 0;
    });
  });
  $effect.pre(() => {
    void parsed.accented;
    untrack(() => {
      const at = picked === undefined ? -1 : rows.indexOf(picked);
      if (at >= 0) active = at;
    });
  });
  function pick(at: number): void {
    active = at;
    picked = rows[at];
  }

  // Ctrl+P khi Bảng lệnh đang mở (và ngược lại) đổi khung sang lối kia với ô trống.
  let shownMode = untrack(() => mode);
  $effect.pre(() => {
    if (mode === shownMode) return;
    shownMode = mode;
    query = "";
    enterWaiting = null;
  });

  // Enter bấm khi danh sách còn đang đọc: đọc xong thì mở dòng đầu, trừ khi chữ trong ô đã đổi hoặc có nguồn lỗi.
  $effect(() => {
    if (enterWaiting === null || (pending && rows.length === 0)) return;
    const beside = enterWaiting === "beside";
    untrack(() => {
      enterWaiting = null;
      if (failure === null) choose(rows[active], beside);
    });
  });

  // Khung canh theo vùng giữa chứ không theo cửa sổ. `<dialog>` nằm ở lớp trên cùng nên không canh theo cha được,
  // phải đo một khối rỗng cùng chỗ.
  let left = $state(0);
  let width = $state(0);
  $effect(() => {
    if (!anchor) return;
    const node = anchor;
    const measure = () => {
      const rect = node.getBoundingClientRect();
      left = rect.left;
      width = rect.width;
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    return () => observer.disconnect();
  });

  let restore: () => void = () => undefined;
  let closed = false;

  onMount(() => {
    const page = dialog?.ownerDocument;
    const opener = page?.activeElement;
    const selection = page?.getSelection();
    const current = saveSelection(selection);
    // Ô nhập tự nhớ vùng chọn; trang giấy thì vùng chọn mất khi ô tìm nhận focus.
    const saved =
      opener !== page?.body &&
      opener?.contains(current?.range.startContainer ?? null)
        ? current
        : undefined;
    restore = () => {
      if (!(opener instanceof HTMLElement) || !opener.isConnected) return;
      opener.focus({ preventScroll: true });
      if (saved) restoreSelection(selection, saved);
    };
    dialog?.showModal();
    input?.focus();
  });

  function close(): void {
    if (closed) return;
    closed = true;
    dialog?.close();
    restore();
    onclose();
  }

  const blocked = (row: PaletteRow) =>
    row.kind === "command"
      ? writeBlock(row.command, {
          readOnlyVault: readOnly,
          paneEditable,
          focusEditable,
        })
      : null;

  function choose(row: PaletteRow | undefined, beside = false): void {
    if (!row || blocked(row)) return;
    close();
    if (row.kind === "command") onrun(row.command);
    else if (beside && onopenbeside) onopenbeside(row);
    else onopen(row);
  }

  function onkeydown(event: KeyboardEvent): void {
    if (isComposing(event)) {
      // Esc lúc đang ghép chữ chỉ hủy tổ hợp: chặn yêu cầu đóng mặc định của `<dialog>`.
      if (event.key === "Escape") event.preventDefault();
      return;
    }
    switch (event.key) {
      case "ArrowDown":
      case "ArrowUp":
        event.preventDefault();
        move(event.key === "ArrowDown" ? 1 : -1);
        break;
      case "Enter":
        // Enter trên nút Thử lại là của nút.
        if (event.target !== input) return;
        event.preventDefault();
        // Giữ phím Enter từ thao tác trước không được chạy luôn dòng đầu.
        if (event.repeat) return;
        if (pending && rows.length === 0)
          enterWaiting = event.ctrlKey ? "beside" : "open";
        else choose(rows[active], event.ctrlKey);
        break;
      case "Escape":
        event.preventDefault();
        close();
        break;
      case "Tab":
        // Ô tìm là chỗ dừng Tab duy nhất của khung, trừ khi có nút Thử lại.
        event.preventDefault();
        stepFocus(event.shiftKey ? -1 : 1);
        break;
    }
  }

  function stepFocus(step: 1 | -1): void {
    const stops = Array.from(
      dialog?.querySelectorAll<HTMLElement>(
        "[role=combobox], [data-load-error] button",
      ) ?? [],
    );
    const at = stops.findIndex((stop) => stop.matches(":focus"));
    stops.at((at + step) % stops.length)?.focus();
  }

  function retry(again: () => void): void {
    // Nút biến mất khi bắt đầu đọc lại.
    input?.focus();
    again();
  }

  function move(step: 1 | -1): void {
    pick(stepRow(rows.length, active, step));
    // Về dòng đầu thì cuộn hẳn lên để thấy cả tên nhóm.
    if (active === 0) results?.scrollTo({ top: 0 });
    else
      dialog
        ?.querySelector(`[data-row="${active}"]`)
        ?.scrollIntoView({ block: "nearest" });
  }

  // Chỉ đóng khi cả lúc nhấn và lúc nhả đều ở nền: kéo bôi chữ trong ô tìm rồi nhả ra ngoài không được đóng khung.
  let pressedBackdrop = false;
  function onBackdrop(event: MouseEvent): boolean {
    if (event.target !== dialog || !dialog) return false;
    const box = dialog.getBoundingClientRect();
    return (
      event.clientX < box.left ||
      event.clientX > box.right ||
      event.clientY < box.top ||
      event.clientY > box.bottom
    );
  }
</script>

<div class="anchor" bind:this={anchor}></div>

<dialog
  bind:this={dialog}
  aria-label={label}
  style:--area-left={`${left}px`}
  style:--area-width={`${width}px`}
  {onkeydown}
  oncancel={(event) => {
    event.preventDefault();
    close();
  }}
  onclose={close}
  onpointerdown={(event) => (pressedBackdrop = onBackdrop(event))}
  onclick={(event) => {
    if (pressedBackdrop && onBackdrop(event)) close();
  }}
>
  <div class="search">
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path
        d="M15.6 15.6 21 21M17.6 10.8a6.8 6.8 0 1 1-13.6 0 6.8 6.8 0 0 1 13.6 0Z"
      />
    </svg>
    <input
      bind:this={input}
      bind:value={query}
      oninput={() => (enterWaiting = null)}
      type="text"
      role="combobox"
      autocomplete="off"
      spellcheck="false"
      aria-label={label}
      aria-autocomplete="list"
      aria-expanded={rows.length > 0}
      aria-controls={`${id}-results`}
      aria-activedescendant={rows.length > 0
        ? `${id}-row-${active}`
        : undefined}
      placeholder={t(
        mode === "commands" && wiki.off
          ? "command_palette.placeholder.commands_plain"
          : `command_palette.placeholder.${mode}`,
      )}
    />
    <span class="scope">{t(`command_palette.scope.${parsed.scope}`)}</span>
  </div>

  <div class="results" bind:this={results}>
    <div id={`${id}-results`} role="listbox" aria-label={label}>
      {#each groups as group, position (group.code)}
        <div role="group" aria-labelledby={`${id}-${group.code}`}>
          <p class="heading" id={`${id}-${group.code}`}>
            {#if group.code === "resume" || group.code === "recent"}
              {t(`command_palette.group.${group.code}`)}
            {:else}
              {t("command_palette.group.counted", {
                group: t(`command_palette.group.${group.code}`),
                count: group.total,
              })}
            {/if}
          </p>
          {#each group.rows as row, offset (offset)}
            {@const at = starts[position] + offset}
            {@const text = rowText(row)}
            {@const off = blocked(row)}
            <button
              type="button"
              role="option"
              class="row"
              class:off={off !== null}
              id={`${id}-row-${at}`}
              data-row={at}
              tabindex="-1"
              aria-selected={at === active}
              aria-disabled={off !== null || undefined}
              onmousedown={(event) => event.preventDefault()}
              onpointermove={() => pick(at)}
              onclick={() => choose(row)}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d={ICONS[row.kind]} />
              </svg>
              <span class="text">
                {text.title}
                <small>{text.detail}</small>
              </span>
              {#if off}
                <span class="reason">{t(`command_palette.${off}`)}</span>
              {:else if text.shortcut}
                <kbd>{text.shortcut}</kbd>
              {/if}
            </button>
          {/each}
          {#if group.total > group.rows.length}
            <p class="note">
              {t("command_palette.more", {
                count: group.total - group.rows.length,
              })}
            </p>
          {/if}
        </div>
      {/each}
    </div>
    {#if docsPending}
      <div class="note"><LoadingState /></div>
    {:else if listsDocs && error !== null}
      <div class="note" data-load-error>
        <ErrorState {error} onretry={onretry && (() => retry(onretry))} />
      </div>
    {/if}
    {#if listsProfiles && wiki.loading}
      <div class="note">
        <LoadingState label={t("command_palette.profiles_loading")} />
      </div>
    {:else if listsProfiles && wiki.error !== null}
      {@const again = wiki.onretry}
      <div class="note" data-load-error>
        <ErrorState
          error={wiki.error}
          onretry={again && (() => retry(again))}
        />
      </div>
    {/if}
    {#if rows.length === 0 && !pending && !unread}
      <p class="note" role="status">
        {t(
          parsed.scope === "profile" && wiki.off
            ? "command_palette.wiki_off"
            : nothingToOpen
              ? "command_palette.no_chapter"
              : "command_palette.no_match",
        )}
      </p>
    {/if}
  </div>

  <p class="foot">{foot}</p>
</dialog>

<style>
  .anchor {
    block-size: 0;
  }

  /* A24 `.pal`: rộng 620 px, cách đỉnh vùng app 70 px (token gần nhất 72 px). */
  dialog {
    --side: var(--space-4);
    --width: min(620px, var(--area-width) - 2 * var(--side));
    position: fixed;
    inset-block: calc(var(--frame-height) + var(--space-8)) auto;
    inset-inline: calc(
        var(--area-left) + (var(--area-width) - var(--width)) / 2
      )
      auto;
    box-sizing: border-box;
    inline-size: var(--width);
    max-inline-size: none;
    max-block-size: calc(
      100vh - var(--frame-height) - var(--space-8) - var(--space-4)
    );
    margin: 0;
    padding: 0;
    overflow: hidden;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
    box-shadow: var(--shadow-overlay);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  /* A24 `.ov.top`: nhạt hơn nền của hộp thoại (0.32) để còn thấy chỗ đang viết. */
  dialog::backdrop {
    background: rgb(var(--shadow-rgb) / 0.18);
  }

  .search {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-4);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: var(--color-text-muted);
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* Ô tìm luôn giữ focus khi khung mở, nên con trỏ chữ là dấu focus (A24 `.pq input`). */
  input {
    flex: 1;
    min-inline-size: 0;
    block-size: calc(var(--control-height) + var(--space-1));
    padding: 0;
    border: 0;
    outline: none;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: var(--font-size-heading);
  }

  input::placeholder {
    color: var(--color-text-muted);
    opacity: 1;
  }

  .scope {
    flex: none;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  /* Cao nhất 400 px như bản sao (32 × 12,5). */
  .results {
    flex: 0 1 auto;
    min-block-size: 0;
    max-block-size: calc(var(--control-height) * 12.5);
    padding: var(--space-2);
    overflow-y: auto;
  }

  .heading {
    margin: var(--space-2) var(--space-3) var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    box-sizing: border-box;
    inline-size: 100%;
    min-block-size: calc(var(--control-height) + var(--space-2));
    padding: var(--space-1) var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  /* Không có nền rê chuột riêng: chuột di chuyển thì dời dòng đang chọn, như `Dropdown` (HD-277). */
  .row[aria-selected="true"] {
    background: var(--color-selected);
  }

  .row.off {
    color: var(--color-text-muted);
    cursor: default;
  }

  .text {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  small {
    margin-inline-start: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  .reason {
    flex: none;
    font-size: var(--font-size-label);
  }

  kbd {
    flex: none;
    padding: 0 var(--space-1);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--space-1);
    background: var(--color-bg);
    color: var(--color-text-muted);
    font: inherit;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .note {
    margin: var(--space-2) var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .foot {
    flex: none;
    margin: 0;
    padding: var(--space-2) var(--space-4);
    border-block-start: var(--border-width) solid var(--color-line);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* Tương phản cao bỏ màu nền: dòng đang chọn cần viền mới thấy. */
  @media (forced-colors: active) {
    .row[aria-selected="true"] {
      outline: var(--focus-ring-width) solid Highlight;
      outline-offset: calc(-1 * var(--focus-ring-width));
    }
  }
</style>
