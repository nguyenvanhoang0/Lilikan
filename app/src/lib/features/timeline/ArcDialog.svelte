<!-- Hộp Arc (phiếu P-B70). Tạo: tên và dãy Chương. Sửa: tên, danh sách thành viên để gỡ, và mục thêm một dãy. Sửa không
     điền sẵn Từ, Đến: Arc có thể rời rạc, lưu lại cả dãy sẽ kéo Chương chèn giữa vào Arc. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import type { TlArc } from "../../types/gen/TlArc";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { holdUnsaved } from "../../workspace/unsaved-entry.svelte";
  import { chapterLabel, shownName } from "./labels";
  import {
    arcMembers,
    chapterRange,
    hasText,
    memberChange,
    type ArcChange,
    type Board,
  } from "./timeline";

  interface Props {
    open: boolean;
    board: Board;
    // null là Arc mới.
    arc: TlArc | null;
    // Đang chờ lõi: hộp ở lại và không gửi thêm.
    busy: boolean;
    // Câu báo của lượt gửi vừa lỗi, đã qua t(); rỗng khi không có.
    error: string;
    onsave: (change: ArcChange) => void;
  }

  let { open = $bindable(), board, arc, busy, error, onsave }: Props = $props();

  let title = $state(untrack(() => arc?.title ?? ""));
  let from = $state("");
  let to = $state("");
  let list = $state<HTMLElement>();
  const removed = new SvelteSet<string>();

  // Giữ thành viên lúc mở hộp: lượt sửa sau một lượt chưa rõ kết quả phải tính từ cùng một mốc.
  const members = untrack(() =>
    arc ? arcMembers(board, arc.arc_id) : { chapters: [], scenes: [] },
  );
  const rows = $derived(
    [
      ...members.chapters.map((chapter) => ({
        id: chapter.chapter_id,
        label: chapterLabel(chapter),
      })),
      ...members.scenes.map((scene) => ({
        id: scene.scene_id,
        label: t("timeline.arc.scene_member", { name: shownName(scene.title) }),
      })),
    ].filter(({ id }) => !removed.has(id)),
  );
  const volumeTitles = $derived(
    new Map<string, string>(
      board.volumes.map(({ volume_id, title }) => [volume_id, title]),
    ),
  );
  const options = $derived([
    { value: "", label: t("timeline.arc.blank") },
    ...board.chapters.map((chapter) => ({
      value: chapter.chapter_id,
      label: chapterLabel(chapter),
      description:
        volumeTitles.get(chapter.volume_id ?? "") ?? t("timeline.outside"),
    })),
  ]);
  const range = $derived(chapterRange(board, from, to));
  const ready = $derived(
    !busy &&
      range !== null &&
      // Arc cũ vốn trống tên thì vẫn sửa thành viên được.
      (hasText(title) || (arc !== null && !hasText(arc.title))),
  );

  holdUnsaved({
    unsaved: () =>
      open &&
      (title.trim() !== (arc?.title ?? "").trim() ||
        from !== "" ||
        to !== "" ||
        removed.size > 0),
    busy: () => busy,
    discard: () => (open = false),
  });

  // Điền một ô thì ô kia đang trống lấy theo; bỏ trống một ô thì bỏ cả dãy.
  function setFrom(value: string): void {
    from = value;
    if (!value || !to) to = value;
  }

  function setTo(value: string): void {
    to = value;
    if (!value || !from) from = value;
  }

  // Nút vừa bấm biến mất cùng dòng: focus sang dòng kế, hết dòng thì về danh sách.
  async function remove(id: string, index: number): Promise<void> {
    removed.add(id);
    await tick();
    const buttons = list?.querySelectorAll("button") ?? [];
    (buttons[Math.min(index, buttons.length - 1)] ?? list)?.focus();
  }

  function submit(event?: Event): void {
    event?.preventDefault();
    if (!ready || range === null) return;
    onsave({
      arc_id: arc?.arc_id ?? null,
      title: title.trim(),
      color: arc?.color ?? null,
      ...memberChange(members, removed, range),
    });
  }

  // Enter khi đang ghép chữ thuộc bộ gõ, không gửi hộp.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && isComposing(event)) event.preventDefault();
  }
</script>

<Dialog
  {busy}
  bind:open
  title={t(arc ? "timeline.arc.edit_title" : "timeline.arc.new_title")}
  size="medium"
>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form inert={busy} onsubmit={submit} {onkeydown}>
    <TextField label={t("timeline.arc.name")} bind:value={title} required />
  </form>
  {#if arc}
    <h3>{t("timeline.arc.members", { count: rows.length })}</h3>
    <ul
      inert={busy}
      bind:this={list}
      tabindex="-1"
      aria-label={t("timeline.arc.member_list")}
      data-arc-members
    >
      {#each rows as { id, label }, index (id)}
        <li>
          <span>{label}</span>
          <button
            type="button"
            aria-label={t("timeline.arc.remove", { name: label })}
            title={t("timeline.arc.remove", { name: label })}
            onclick={() => void remove(id, index)}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 6l12 12M18 6 6 18" />
            </svg>
          </button>
        </li>
      {:else}
        <li>{t("timeline.arc.no_members")}</li>
      {/each}
    </ul>
  {/if}
  {#if board.chapters.length > 0}
    <div class="range" inert={busy} data-arc-range>
      {#if arc}<h3>{t("timeline.arc.add_range")}</h3>{/if}
      <div class="field">
        <span>{t("timeline.arc.from")}</span>
        <Dropdown
          label={t("timeline.arc.from")}
          {options}
          value={from}
          onchange={setFrom}
        />
      </div>
      <div class="field">
        <span>{t("timeline.arc.to")}</span>
        <Dropdown
          label={t("timeline.arc.to")}
          {options}
          value={to}
          onchange={setTo}
        />
      </div>
      {#if range === null}
        <p class="error" role="alert">{t("timeline.arc.reversed")}</p>
      {/if}
      <p>{t("timeline.arc.note")}</p>
    </div>
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#snippet footer()}
    <Button
      label={t("timeline.cancel")}
      disabled={busy}
      onclick={() => (open = false)}
    />
    <Button
      label={t("timeline.arc.save")}
      variant="primary"
      disabled={!ready}
      onclick={() => submit()}
    />
  {/snippet}
</Dialog>

<style>
  h3 {
    margin: var(--space-3) 0 var(--space-1);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  ul {
    max-block-size: calc(var(--space-8) * 3);
    margin: 0;
    padding: 0;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    list-style: none;
    overflow: auto;
  }

  ul:focus-visible,
  li button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-3);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  li span {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  li button {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: var(--space-5);
    block-size: var(--space-5);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  li button:hover {
    background: var(--color-selected);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }

  .range {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-block-start: var(--space-3);
  }

  .range h3 {
    margin: 0;
  }

  /* `.frow`: cột nhãn 110 px, ô chọn lấp phần còn lại. */
  .field {
    --label-width: calc(var(--space-8) + var(--space-6) + var(--space-1) * 1.5);
    display: grid;
    grid-template-columns: var(--label-width) minmax(0, 1fr);
    align-items: center;
    gap: var(--space-3);
  }

  .field > span {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .error {
    color: var(--color-error);
  }
</style>
