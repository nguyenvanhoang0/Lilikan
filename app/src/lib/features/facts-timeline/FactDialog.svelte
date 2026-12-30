<!-- Hộp ghi và hộp sửa một bản ghi (phiếu P-E24; A25 `a25ed`, A5 `.wt-form`). Ghi thì chọn trường, hồ sơ và Chương bắt
     đầu; sửa thì trường cố định, đổi được giá trị và hai biên. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Picker from "../../ui/overlay/Picker.svelte";
  import {
    chapterIndex,
    isLost,
    type Bound,
    type EditFields,
    type FactBoard,
    type FactItem,
    type RecordFields,
  } from "./facts";
  import { attributeName, chapterName, typeName } from "./labels";

  interface Props {
    open: boolean;
    board: FactBoard;
    // Trống là ghi mới.
    fact: FactItem | null;
    // Giao điểm đang chọn, để điền sẵn khi ghi mới.
    profileId: string;
    code: string | null;
    chapter: number;
    // `false` khi đã có nhiều bản ghi bắt đầu ở đúng Chương đó.
    onsave: (fields: RecordFields | EditFields) => boolean;
  }

  let {
    open = $bindable(),
    board,
    fact,
    profileId,
    code,
    chapter,
    onsave,
  }: Props = $props();

  const initial = untrack(() => ({
    fact,
    start: fact?.start ?? {
      mode: "chapter" as const,
      chapter_id: board.chapters[chapter]?.chapter_id ?? null,
    },
    end: fact?.end ?? { mode: "ongoing" as const, chapter_id: null },
  }));

  const id = $props.id();
  let form = $state<HTMLFormElement>();
  let owner = $state(untrack(() => fact?.profile_id ?? profileId));
  let attribute = $state(
    untrack(
      () => fact?.attribute_code ?? code ?? board.attributes[0]?.code ?? "",
    ),
  );
  let value = $state(initial.fact?.value ?? "");
  let undecided = $state(initial.fact !== null && initial.fact.value === null);
  let start = $state(optionOf(initial.start));
  let end = $state(optionOf(initial.end));
  let tried = $state(false);
  let taken = $state(false);

  const chapters = $derived(
    board.chapters.map((item) => ({
      value: item.chapter_id,
      label: chapterName(item),
    })),
  );
  const starts = $derived([
    ...(fact ? specials(["unknown"], initial.start) : []),
    ...chapters,
  ]);
  const ends = $derived([
    ...specials(["ongoing", "unknown"], initial.end),
    // Biên cuối không thuộc khoảng: giá trị sau bắt đầu ở Chương này.
    ...chapters.map(({ value: id, label }) => ({
      value: id,
      label: t("facts_timeline.dialog.end_chapter", { chapter: label }),
    })),
  ]);
  // Chỉ kiểm khi cả hai biên có vị trí, nên bản ghi mất Chương vẫn sửa được giá trị (P-K06 Bất biến 4).
  const reversed = $derived.by(() => {
    const from = chapterIndex(board, boundOf(start));
    const to = chapterIndex(board, boundOf(end));
    return from !== null && to !== null && to <= from;
  });
  const valueMissing = $derived(!undecided && value.trim() === "");

  // Hộp dùng chung đặt focus vào nút × khi mở; ở đây việc đầu tiên là điền giá trị. Đang «Chưa xác định» thì ô
  // Giá trị khóa nên tới ô đánh dấu.
  $effect(() => {
    if (open)
      void tick().then(() =>
        form?.querySelector<HTMLElement>(".value input:enabled")?.focus(),
      );
  });

  function optionOf({ mode, chapter_id }: Bound): string {
    return mode === "chapter" ? (chapter_id ?? "") : mode;
  }

  function boundOf(option: string): Bound {
    return option === "ongoing" || option === "unknown"
      ? { mode: option, chapter_id: null }
      : { mode: "chapter", chapter_id: option };
  }

  function specials(modes: readonly ("ongoing" | "unknown")[], kept: Bound) {
    return [
      ...(isLost(board, kept)
        ? [{ value: optionOf(kept), label: t("facts_timeline.bound.gone") }]
        : []),
      ...modes.map((mode) => ({
        value: mode,
        label: t(`facts_timeline.bound.${mode}`),
      })),
    ];
  }

  async function submit(): Promise<void> {
    tried = true;
    if (valueMissing) {
      await tick();
      form?.querySelector<HTMLElement>("[aria-invalid='true']")?.focus();
      return;
    }
    if (!owner || reversed) return;
    const written = undecided ? null : value.trim();
    taken = !onsave(
      fact
        ? { value: written, start: boundOf(start), end: boundOf(end) }
        : {
            profile_id: owner,
            attribute_code: attribute,
            chapter_id: start,
            value: written,
          },
    );
  }
</script>

<Dialog
  bind:open
  size="medium"
  title={fact
    ? t("facts_timeline.dialog.edit_title", {
        attribute: attributeName(board, fact.attribute_code),
        profile:
          board.profiles.find(({ profile_id }) => profile_id === owner)
            ?.title ?? "",
      })
    : t("facts_timeline.dialog.record_title")}
>
  <!-- Enter ở ô Giá trị gửi hộp nhờ nút ở chân hộp nối vào biểu mẫu; đang ghép chữ thì trình duyệt không gửi vì phím
       thuộc bộ gõ. -->
  <form
    {id}
    bind:this={form}
    onsubmit={(event: SubmitEvent) => {
      event.preventDefault();
      void submit();
    }}
  >
    {#if !fact}
      <div class="line">
        <span>{t("facts_timeline.dialog.attribute")}</span>
        <SegmentedControl
          label={t("facts_timeline.dialog.attribute")}
          options={board.attributes.map((item) => ({
            value: item.code,
            label: item.name,
          }))}
          value={attribute}
          onchange={(next: string) => {
            attribute = next;
            taken = false;
          }}
        />
      </div>
      <div>
        <Picker
          label={t("facts_timeline.dialog.profile")}
          unit={t("facts_timeline.dialog.profile_unit")}
          groups={[
            {
              title: t("facts_timeline.filter.group"),
              options: board.profiles.map((item) => ({
                value: item.profile_id,
                label: item.title,
                description: typeName(item.type_code),
              })),
            },
          ]}
          bind:value={owner}
          onchange={() => (taken = false)}
        />
        {#if tried && !owner}
          <p class="error" role="alert">
            {t("facts_timeline.dialog.profile_missing")}
          </p>
        {/if}
      </div>
    {/if}
    <div class="value">
      <TextField
        label={t("facts_timeline.dialog.value")}
        bind:value
        disabled={undecided}
        error={tried && valueMissing
          ? t("facts_timeline.dialog.value_missing")
          : undefined}
      />
      <Checkbox
        label={t("facts_timeline.dialog.undecided")}
        bind:checked={undecided}
      />
    </div>
    <div>
      <Dropdown
        label={t("facts_timeline.dialog.start")}
        options={starts}
        bind:value={start}
        onchange={() => (taken = false)}
      />
      {#if taken}
        <p class="error" role="alert">
          {t("facts_timeline.dialog.start_taken")}
        </p>
      {/if}
    </div>
    {#if fact}
      <div>
        <Dropdown
          label={t("facts_timeline.dialog.end")}
          options={ends}
          bind:value={end}
        />
        {#if reversed}
          <p class="error" role="alert">
            {t("facts_timeline.dialog.end_not_after_start")}
          </p>
        {/if}
      </div>
    {:else}
      <p class="hint">{t("facts_timeline.dialog.record_hint")}</p>
    {/if}
    <div class="line">
      <span>{t("facts_timeline.dialog.basis")}</span>
      <span class="hint">{t("facts_timeline.dialog.basis_author")}</span>
    </div>
  </form>
  {#snippet footer()}
    <Button
      label={t("facts_timeline.dialog.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      label={t(
        fact
          ? "facts_timeline.dialog.edit_save"
          : "facts_timeline.dialog.record_save",
      )}
      variant="primary"
      type="submit"
      form={id}
    />
  {/snippet}
</Dialog>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .value {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  p {
    margin: 0;
  }

  .hint {
    color: var(--color-text-muted);
  }

  .hint,
  .error {
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .error {
    color: var(--color-error);
  }
</style>
