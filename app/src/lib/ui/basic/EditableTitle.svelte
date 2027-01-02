<!-- Tên sửa tại chỗ (phiếu P-B57; bản sao B2, B3 `.sh-ed`): tên lớn là nút, bấm vào tên hoặc bút thì ô sửa thay đúng
     chỗ của tên. Ở dòng danh sách, nơi gọi vẽ tên (liên kết) qua `children`, thành phần chỉ thêm bút và ô sửa.
     Bút ẩn bằng `opacity` để giữ chỗ và vẫn nhận Tab. Lưu lỗi thì giữ ô và chữ đã gõ. -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { OpId } from "../../types/gen/OpId";
  import { isComposing } from "../overlay/keyboard";
  import ErrorState from "./ErrorState.svelte";
  import { trackTitleEdit } from "./title-edits";

  interface Props {
    // Tên đang lưu; trống thì hiện `untitled` (đã dịch).
    value: string;
    untitled: string;
    // Lưu tên mới rồi cập nhật `value`; ném lỗi thì ô còn mở. Gửi lại cùng chữ nhận lại cùng `op_id` (MHT-06).
    onsave: (opId: OpId, title: string) => Promise<unknown>;
    // `page`, `heading`: tên lớn, khác nhau cỡ chữ. `row`: dòng danh sách.
    size?: "page" | "heading" | "row";
    // Thẻ bọc tên lớn; trang catalog đã có `<h1>` riêng nên ví dụ dùng `p`.
    tag?: "h1" | "p";
    // `id` của thẻ bọc tên lớn, cho `aria-labelledby` ở nơi gọi.
    id?: string;
    // Kho chỉ đọc: tên là chữ thường, không có bút.
    readOnly?: boolean;
    editing?: boolean;
    children?: Snippet;
    // Nơi nhận focus sau khi xong, khi tên nằm ngoài thành phần (dòng Quyển).
    returnFocus?: () => HTMLElement | null | undefined;
  }

  let {
    value,
    untitled,
    onsave,
    size = "row",
    tag = "h1",
    id,
    readOnly = false,
    editing = $bindable(false),
    children,
    returnFocus,
  }: Props = $props();

  const uid = $props.id();
  const errorId = `${uid}-error`;
  // Nơi gọi có thể dựng thành phần khi `editing` đã bật: ô bắt đầu từ tên đang lưu, không phải chữ trống.
  let text = $state(untrack(() => value));
  let saving = $state(false);
  let error = $state.raw<unknown>(null);
  let root = $state<HTMLDivElement>();
  let input = $state<HTMLInputElement>();
  // Lượt lưu chưa thành công: cùng chữ thì gửi lại cùng `op_id`, chữ khác là yêu cầu mới.
  let pending: { title: string; opId: OpId } | null = null;
  // Lượt chốt đang chạy: gọi thêm thì chờ chung, không gửi hai lần.
  let committing: Promise<boolean> | null = null;

  const shown = $derived(value || untitled);
  const label = $derived(t("ui.basic.editable_title.rename", { title: shown }));

  // Lõi từ chối ký tự điều khiển: xuống dòng và tab trong chữ dán vào thành dấu cách.
  function singleLine(raw: string): string {
    return raw.replace(/\r\n|[\t\n\v\f\r\u0085\u2028\u2029]/gu, " ");
  }

  export async function edit() {
    if (readOnly || editing) return;
    text = value;
    editing = true;
    await tick();
    input?.focus();
    input?.select();
  }

  async function close() {
    // Chỉ trả focus khi ô còn giữ focus; tác giả đã sang chỗ khác thì không kéo về.
    // Rời trang khi đang lưu thì ô đã bị gỡ và `bind:this` là `null`.
    const refocus = input ? input === input.ownerDocument.activeElement : false;
    // Đặt trước khi gỡ ô: `blur` phát lúc gỡ không được lưu.
    editing = false;
    error = null;
    pending = null;
    await tick();
    if (!refocus) return;
    const name = returnFocus
      ? returnFocus()
      : root?.querySelector<HTMLElement>("a[href], button");
    name?.focus();
  }

  $effect(() => {
    if (editing) return trackTitleEdit(commit);
  });

  // `true` khi ô đã đóng: lưu xong hoặc tên không đổi.
  function commit(): Promise<boolean> {
    if (!editing) return Promise.resolve(true);
    committing ??= save().finally(() => {
      committing = null;
    });
    return committing;
  }

  async function save(): Promise<boolean> {
    const title = singleLine(text);
    // Lõi bỏ khoảng trắng hai đầu nên chỉ khác ở đó là không đổi.
    if (title.replace(/^\p{White_Space}+|\p{White_Space}+$/gu, "") === value) {
      await close();
      return true;
    }
    if (pending?.title !== title) pending = { title, opId: newOpId() };
    saving = true;
    error = null;
    try {
      await onsave(pending.opId, title);
    } catch (received) {
      error = received;
      return false;
    } finally {
      saving = false;
    }
    await close();
    return true;
  }

  function retry() {
    // Nút Thử lại biến mất khi gửi, nên đưa focus về ô trước.
    input?.focus();
    void commit();
  }

  function fieldKeys(event: KeyboardEvent) {
    if (isComposing(event)) return;
    if (event.key === "Enter") {
      event.preventDefault();
      if (!event.repeat) void commit();
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      if (!saving) void close();
    }
  }

  function normalize(event: Event & { currentTarget: HTMLInputElement }) {
    if (event instanceof InputEvent && event.isComposing) return;
    const field = event.currentTarget;
    const clean = singleLine(field.value);
    if (clean === field.value) return;
    const caret = field.selectionStart;
    field.value = clean;
    field.setSelectionRange(caret, caret);
    text = clean;
  }

  function leave(event: FocusEvent) {
    // Cửa sổ mất focus thì ô vẫn là phần tử đang chọn; bấm Thử lại thì nút tự gửi.
    if (
      input === input?.ownerDocument.activeElement ||
      (event.relatedTarget instanceof Node &&
        root?.contains(event.relatedTarget))
    )
      return;
    void commit();
  }

  function nameKeys(event: KeyboardEvent) {
    if (event.key !== "F2" || editing || readOnly) return;
    event.preventDefault();
    void edit();
  }
</script>

{#snippet field()}
  <input
    bind:this={input}
    class="field"
    type="text"
    autocomplete="off"
    bind:value={text}
    readonly={saving}
    aria-label={label}
    aria-busy={saving || undefined}
    aria-invalid={error !== null || undefined}
    aria-describedby={error !== null ? errorId : undefined}
    oninput={normalize}
    onkeydown={fieldKeys}
    onblur={leave}
  />
{/snippet}

<!-- F2 nổi lên từ liên kết hoặc nút đang có focus trong dòng. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={root}
  class="editable {size}"
  class:editing
  data-title-edit
  onkeydown={nameKeys}
>
  <div class="line">
    {#if size === "row"}
      {#if editing}
        {@render field()}
      {:else}
        {@render children?.()}
      {/if}
    {:else}
      <svelte:element this={tag} {id} class="title">
        {#if editing}
          {@render field()}
        {:else if readOnly}
          {shown}
        {:else}
          <button
            class="name"
            type="button"
            title={t("ui.basic.editable_title.hint")}
            onclick={() => void edit()}
          >
            {shown}
          </button>
        {/if}
      </svelte:element>
    {/if}
    {#if !editing && !readOnly}
      <button
        class="pencil"
        type="button"
        aria-label={label}
        onclick={() => void edit()}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path
            d="m4 20 5-1 11-11-4-4L5 15l-1 5ZM14 6l4 4"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
      </button>
    {/if}
  </div>
  {#if error !== null}
    <div id={errorId} class="error">
      <ErrorState {error} onretry={retry} />
    </div>
  {/if}
</div>

<style>
  .editable {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
    max-inline-size: 100%;
  }

  .row {
    flex: 1 1 auto;
  }

  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  /* Tên lớn: vùng rê chuột ôm sát tên và bút, không kéo hết bề ngang trang. */
  .page:not(.editing) .line,
  .heading:not(.editing) .line {
    align-self: flex-start;
    max-inline-size: 100%;
  }

  .title {
    margin: 0;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .editing .title {
    flex: 1 1 auto;
  }

  .page .title {
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
  }

  .heading .title {
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  /* Như `.sh-ed` của bản sao B2: nút và ô chiếm đúng chỗ của chữ, đệm 2 px bù bằng lề âm. */
  .name,
  .field {
    display: block;
    box-sizing: border-box;
    margin: 0 calc(var(--space-1) / -2);
    padding: 0 calc(var(--space-1) / 2);
    border: 0;
    border-radius: calc(var(--radius-control) / 2);
    background: transparent;
    color: inherit;
    font: inherit;
    letter-spacing: inherit;
    text-align: start;
  }

  .name {
    max-inline-size: calc(100% + var(--space-1));
    overflow-wrap: anywhere;
    cursor: text;
  }

  .field {
    inline-size: calc(100% + var(--space-1));
    block-size: 1lh;
    background: var(--color-paper);
    outline: var(--border-width) solid var(--color-line);
    outline-offset: var(--border-width);
  }

  /* Đầu Studio là một hàng nhiều mục: ô rộng cố định khi còn chỗ, co lại ở cửa sổ hẹp. */
  .heading.editing {
    flex: 0 1 calc(var(--space-8) * 5);
  }

  .field[aria-invalid="true"] {
    outline-color: var(--color-error);
  }

  .name:focus-visible,
  .field:focus-visible,
  .pencil:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  /* Bút luôn giữ chỗ; lề âm để nút cao hơn dòng chữ không làm dòng cao thêm. */
  .pencil {
    flex: none;
    display: grid;
    place-items: center;
    box-sizing: border-box;
    inline-size: var(--space-5);
    block-size: var(--space-5);
    margin-block: calc((1lh - var(--space-5)) / 2);
    padding: 0;
    border: 0;
    border-radius: calc(var(--radius-control) / 2);
    background: transparent;
    color: var(--color-text-muted);
    font: inherit;
    cursor: pointer;
    opacity: var(--editable-title-pencil, 0);
  }

  .row .pencil {
    margin-inline-start: auto;
  }

  .line:hover .pencil,
  .line:has(:focus-visible) .pencil {
    opacity: 1;
  }

  .pencil:hover {
    background: var(--color-selected);
    color: var(--color-text);
  }

  .pencil svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
  }

  .error {
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-regular);
  }
</style>
