<!-- Bảng sửa lịch ở mức Cơ bản (A16 mục 2). Mỗi bậc chỉ có việc lõi nhận: bậc gom đều sửa con số, bậc bảng sửa độ
     dài đoạn và ô nhận phần dư, bậc chia nhỏ và bậc gốc chỉ đọc. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { FieldError } from "../../types/gen/FieldError";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import AnchorField from "./AnchorField.svelte";
  import {
    allowsLeap,
    applyEdit,
    calendarErrors,
    findLevel,
    leapChoice,
    readNumber,
    stepNumber,
    type BasicEdit,
    type CalendarItem,
    type CalendarLevel,
    type CursorPoint,
    type LeapChoice,
    type Position,
    type TemplateCode,
  } from "./calendar";
  import EditField from "./EditField.svelte";
  import { capitalize, showNumber } from "./labels";
  import { explain, type Problem } from "./problems";
  import RebuildDialog from "./RebuildDialog.svelte";
  import TemplateCards from "./TemplateCards.svelte";

  interface Props {
    calendar: CalendarItem;
    point: CursorPoint;
    writable: boolean;
    example: (code: TemplateCode, point: CursorPoint) => Position | null;
    onedit: (edit: BasicEdit) => readonly FieldError[];
    onrebuild: (code: TemplateCode) => void;
  }

  let { calendar, point, writable, example, onedit, onrebuild }: Props =
    $props();

  interface Draft {
    text: string;
    problem?: Problem;
    // Việc sửa đã bị từ chối, dựng lại được trên lịch hiện tại.
    edit?: () => BasicEdit;
  }

  const LEAPS: readonly LeapChoice[] = ["none", "four", "gregorian"];

  // Chữ đang gõ và lỗi của từng ô, theo khóa của ô. Ô không có ở đây hiện giá trị của lịch.
  let drafts = $state<Partial<Record<string, Draft>>>({});
  let nameField = $state<{ focus(): void }>();
  let panel = $state<HTMLElement>();
  let rebuilding = $state<TemplateCode | null>(null);

  // Đổi mẫu thì các bậc là bậc khác, chữ gõ dở của bậc cũ không còn chỗ.
  // Qua `$derived` để chỉ chạy khi mã mẫu đổi, không phải mỗi lần lịch đổi.
  const template = $derived(calendar.template_code);
  $effect(() => {
    void template;
    untrack(() => (drafts = {}));
  });

  // Lỗi tính trên lịch lúc đó. Lịch đổi thì con số trong câu đã cũ, nên tính lại; chữ vừa gõ còn nguyên.
  $effect(() => {
    void calendar;
    untrack(() => {
      for (const draft of Object.values(drafts)) {
        if (!draft?.edit) continue;
        const edit = draft.edit();
        const [error] = calendarErrors(applyEdit(calendar, edit));
        draft.problem = error && explain(calendar, edit, error);
      }
    });
  });

  const levelName = (id: string): string => findLevel(calendar, id)?.name ?? "";
  const simple = $derived(
    calendar.levels.filter(({ spec }) => spec.kind !== "table"),
  );
  const leapLevels = $derived(calendar.levels.filter(allowsLeap));
  const elsewhere = (levelId: string): string | undefined =>
    Object.values(drafts).find(
      (draft) => draft?.problem?.elsewhere?.level_id === levelId,
    )?.problem?.elsewhere?.message;

  // Mở từ tên lịch trên làn. Kho chỉ đọc thì ô tên bị tắt, nên focus vào cả bảng để vẫn xem được.
  export function open(): void {
    if (writable) nameField?.focus();
    else panel?.focus();
  }

  // Lưu được thì bỏ chữ gõ dở; bị từ chối thì giữ chữ và nói lý do.
  function save(key: string, text: string, edit: () => BasicEdit): void {
    const tried = edit();
    const [error] = onedit(tried);
    drafts[key] = error
      ? { text, problem: explain(calendar, tried, error), edit }
      : undefined;
  }

  function reject(key: string, text: string, messageKey: string): void {
    drafts[key] = { text, problem: { message: t(messageKey) } };
  }

  // Ô đã báo lỗi mà chữ chưa đổi thì rời ô không gửi lại.
  function pending(key: string, current: string): string | null {
    const draft = drafts[key];
    if (!draft || draft.problem) return null;
    if (draft.text.trim() !== current) return draft.text;
    drafts[key] = undefined;
    return null;
  }

  function commitName(
    key: string,
    current: string,
    blankKey: string,
    edit: (name: string) => BasicEdit,
  ): void {
    const text = pending(key, current);
    if (text === null) return;
    const name = text.trim();
    if (name === "") reject(key, text, blankKey);
    else save(key, text, () => edit(name));
  }

  function commitNumber(
    key: string,
    value: number,
    edit: (value: number) => BasicEdit,
  ): void {
    const text = pending(key, showNumber(value));
    if (text === null) return;
    const next = readNumber(text);
    if (next === null) reject(key, text, "calendar.error.not_number");
    else if (next === value) drafts[key] = undefined;
    else save(key, text, () => edit(next));
  }

  // Bước từ số đang thấy trong ô, kể cả số vừa bị từ chối.
  function step(
    key: string,
    value: number,
    by: 1 | -1,
    edit: (value: number) => BasicEdit,
  ): void {
    const next = stepNumber(readNumber(drafts[key]?.text ?? "") ?? value, by);
    if (next === value) drafts[key] = undefined;
    else save(key, showNumber(next), () => edit(next));
  }

  const setEven =
    (level_id: string) =>
    (n: number): BasicEdit => ({ kind: "set_even", level_id, n });

  // Đọc các đoạn lúc gọi, vì đoạn khác có thể đã đổi sau khi số này bị từ chối.
  const setLength =
    (level_id: string, index: number) =>
    (length: number): BasicEdit => {
      const spec = findLevel(calendar, level_id)?.spec;
      return {
        kind: "set_table",
        level_id,
        lengths: spec?.kind === "table" ? spec.lengths.with(index, length) : [],
        remainder: spec?.kind === "table" ? spec.remainder : null,
      };
    };

  // Bỏ nhuận ở năm lẻ thì cả hàng nhuận biến mất: đưa focus về ô số của bậc đó.
  async function setLeap(level_id: string, leap: LeapChoice): Promise<void> {
    save(`leap.${level_id}`, "", () => ({ kind: "set_leap", level_id, leap }));
    await tick();
    if (!leapLevels.some((level) => level.level_id === level_id))
      panel
        ?.querySelector<HTMLElement>(
          `[data-level="${level_id}"] input[inputmode="decimal"]`,
        )
        ?.focus();
  }

  function rebuild(code: TemplateCode): void {
    rebuilding = null;
    drafts = {};
    onrebuild(code);
  }
</script>

{#snippet stepper(
  sign: 1 | -1,
  label: string,
  key: string,
  value: number,
  edit: (value: number) => BasicEdit,
)}
  <button
    type="button"
    class="step"
    aria-label={t(
      sign === 1 ? "calendar.edit.increase" : "calendar.edit.decrease",
      { label },
    )}
    disabled={!writable}
    onclick={() => step(key, value, sign, edit)}
  >
    <span aria-hidden="true">{sign === 1 ? "+" : "−"}</span>
  </button>
{/snippet}

{#snippet numberField(
  key: string,
  label: string,
  value: number,
  edit: (value: number) => BasicEdit,
)}
  <EditField
    {label}
    size="number"
    text={drafts[key]?.text ?? showNumber(value)}
    message={drafts[key]?.problem?.message}
    disabled={!writable}
    oninput={(text: string) => (drafts[key] = { text })}
    oncommit={() => commitNumber(key, value, edit)}
    oncancel={() => (drafts[key] = undefined)}
  >
    {#snippet before()}{@render stepper(-1, label, key, value, edit)}{/snippet}
    {#snippet after()}{@render stepper(1, label, key, value, edit)}{/snippet}
  </EditField>
{/snippet}

{#snippet levelNameField({ level_id, name }: CalendarLevel)}
  {@const key = `name.${level_id}`}
  <EditField
    label={t("calendar.edit.level_name", { level: name })}
    size="name"
    text={drafts[key]?.text ?? name}
    message={drafts[key]?.problem?.message}
    disabled={!writable}
    oninput={(text: string) => (drafts[key] = { text })}
    oncommit={() =>
      commitName(key, name, "calendar.error.level_name", (value) => ({
        kind: "rename_level",
        level_id,
        name: value,
      }))}
    oncancel={() => (drafts[key] = undefined)}
  />
{/snippet}

<section
  class="box"
  aria-label={t("calendar.edit.label")}
  tabindex="-1"
  bind:this={panel}
  data-calendar-editor
>
  <p class="lead">{t("calendar.edit.lead")}</p>
  <div class="head">
    <i aria-hidden="true"></i>
    <EditField
      bind:this={nameField}
      label={t("calendar.edit.name")}
      size="title"
      text={drafts.name?.text ?? calendar.name}
      message={drafts.name?.problem?.message}
      disabled={!writable}
      oninput={(text: string) => (drafts.name = { text })}
      oncommit={() =>
        commitName(
          "name",
          calendar.name,
          "calendar.error.calendar_name",
          (name) => ({ kind: "rename", name }),
        )}
      oncancel={() => (drafts.name = undefined)}
    />
  </div>

  <div class="row">
    <h3>{t("calendar.edit.rebuild")}</h3>
    <div class="cell">
      <TemplateCards
        label={t("calendar.edit.rebuild")}
        {point}
        {example}
        disabled={!writable}
        onpick={(code: TemplateCode) => (rebuilding = code)}
      />
      <small>{t("calendar.edit.rebuild_hint")}</small>
    </div>
  </div>

  <div class="row">
    <h3>{t("calendar.edit.levels")}</h3>
    <div class="cell">
      {#each simple as level (level.level_id)}
        {@const { level_id, name, spec } = level}
        <div class="level" data-level={level_id}>
          {@render levelNameField(level)}
          {#if spec.kind === "even"}
            <span class="equals" aria-hidden="true">=</span>
            {@render numberField(
              `n.${level_id}`,
              t("calendar.edit.count", {
                level: name,
                unit: levelName(spec.from),
              }),
              spec.n,
              setEven(level_id),
            )}
            <span class="equals">{levelName(spec.from)}</span>
          {:else if spec.kind === "sub"}
            <span class="fixed">
              {t("calendar.edit.divided", {
                unit: levelName(
                  calendar.levels.find((item) => item.spec.kind === "one")
                    ?.level_id ?? "",
                ),
                count: spec.divide,
                level: name,
              })}
            </span>
            <small>{t("calendar.edit.divided_hint")}</small>
          {:else}
            <span class="fixed">
              {t("calendar.edit.base", { level: name })}
            </span>
          {/if}
        </div>
      {/each}
    </div>
  </div>

  {#each calendar.levels as level (level.level_id)}
    {#if level.spec.kind === "table"}
      {@const { level_id, name, spec } = level}
      {@const { lengths, remainder } = spec}
      {@const message = elsewhere(level_id)}
      <div class="row" data-level={level_id}>
        <h3>{capitalize(name)}</h3>
        <div class="cell">
          {@render levelNameField(level)}
          {#if message}
            <p class="error" id={`calendar-${level_id}-error`}>{message}</p>
          {/if}
          <div
            class="parts"
            class:invalid={message !== undefined}
            role="group"
            aria-label={t("calendar.edit.parts", { level: name })}
            aria-describedby={message
              ? `calendar-${level_id}-error`
              : undefined}
          >
            {#each lengths as length, index (index)}
              {@const part = t("calendar.edit.part", {
                level: name,
                index: index + 1,
              })}
              <div class="part" data-part={index + 1}>
                <div class="part-head">
                  <span>{part}</span>
                  <!-- Ô đang nhận phần dư: nút vẫn giữ focus, bấm lại không có gì để đổi. -->
                  <button
                    type="button"
                    class="rest"
                    aria-label={t("calendar.edit.remainder", { part })}
                    title={t("calendar.edit.remainder", { part })}
                    aria-pressed={remainder === index}
                    aria-disabled={remainder === index || undefined}
                    disabled={!writable}
                    onclick={() => {
                      if (remainder !== index)
                        onedit({
                          kind: "set_table",
                          level_id,
                          lengths,
                          remainder: index,
                        });
                    }}
                  >
                    {t("calendar.edit.remainder_short")}
                  </button>
                </div>
                {@render numberField(
                  `length.${level_id}.${index}`,
                  t("calendar.edit.part_length", {
                    part,
                    unit: levelName(spec.from),
                  }),
                  length,
                  setLength(level_id, index),
                )}
              </div>
            {/each}
          </div>
          <small>
            {t("calendar.edit.parts_total", {
              count: lengths.length,
              level: name,
              total: showNumber(lengths.reduce((sum, value) => sum + value, 0)),
              unit: levelName(spec.from),
            })}
          </small>
        </div>
      </div>
    {/if}
  {/each}

  {#each leapLevels as { level_id, name, spec } (level_id)}
    {#if spec.kind === "even"}
      <div class="row">
        <h3>{t("calendar.edit.leap", { level: name })}</h3>
        <!-- Nhóm nút chung không có thuộc tính tắt cho cả nhóm, nên tắt từng lựa chọn. -->
        <div class="cell">
          <SegmentedControl
            label={t("calendar.edit.leap", { level: name })}
            options={LEAPS.map((value) => ({
              value,
              label: t(`calendar.leap.${value}`),
              disabled: !writable,
            }))}
            value={leapChoice(spec.leap)}
            onchange={(leap: LeapChoice) => void setLeap(level_id, leap)}
          />
          {#if !Number.isInteger(spec.n)}
            <small>{t("calendar.edit.leap_fraction")}</small>
          {/if}
          {#if drafts[`leap.${level_id}`]?.problem}
            <p class="error" role="alert">
              {drafts[`leap.${level_id}`]?.problem?.message}
            </p>
          {/if}
        </div>
      </div>
    {/if}
  {/each}

  <div class="row">
    <h3>{t("calendar.anchor.title")}</h3>
    <div class="cell">
      <AnchorField
        anchor={calendar.anchor}
        cursor={point.world_min}
        {writable}
        onsave={(anchor: number) => {
          const edit = { kind: "set_anchor", anchor } as const;
          const [error] = onedit(edit);
          return error ? explain(calendar, edit, error).message : null;
        }}
      />
    </div>
  </div>
</section>

<RebuildDialog
  code={rebuilding}
  calendar={calendar.name}
  onclose={() => (rebuilding = null)}
  onconfirm={rebuild}
/>

<style>
  .box {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  .box:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .lead,
  h3,
  .error {
    margin: 0;
  }

  .head {
    display: flex;
    align-items: start;
    gap: var(--space-3);
    max-inline-size: calc(var(--space-6) * 14);
  }

  .head i {
    flex: none;
    inline-size: var(--space-3);
    block-size: var(--space-3);
    margin-block-start: calc((var(--control-height) - var(--space-3)) / 2);
    border-radius: var(--space-1);
    background: var(--color-accent);
  }

  .row {
    display: grid;
    grid-template-columns: calc(var(--space-6) * 5) minmax(0, 1fr);
    gap: var(--space-4);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-width) solid var(--color-line);
  }

  h3 {
    overflow-wrap: anywhere;
    color: var(--color-text-muted);
    font-size: var(--font-size-body);
    line-height: var(--control-height);
  }

  .cell {
    display: flex;
    flex-direction: column;
    align-items: start;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .level {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    gap: var(--space-2);
  }

  .equals,
  .fixed {
    line-height: var(--control-height);
  }

  .level small {
    align-self: center;
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .parts {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(calc(var(--space-6) * 4 + var(--space-5)), 1fr)
    );
    gap: var(--space-2);
    inline-size: 100%;
  }

  .parts.invalid {
    border-radius: var(--radius-control);
    outline: var(--border-width) solid var(--color-error);
    outline-offset: var(--space-1);
  }

  .part {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-2);
    border-radius: var(--radius-control);
    background: var(--color-bg);
  }

  .part-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1);
    overflow-wrap: anywhere;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .step,
  .rest {
    flex: none;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  .step {
    inline-size: calc(var(--space-6) - var(--space-1));
    block-size: var(--control-height);
    padding: 0;
  }

  .rest {
    min-block-size: var(--space-5);
    padding-inline: var(--space-2);
    font-size: var(--font-size-label);
  }

  .step:hover:not(:disabled),
  .rest:hover:not(:disabled, [aria-disabled="true"]) {
    background: var(--color-selected);
  }

  .rest[aria-pressed="true"] {
    border-color: var(--color-accent);
    background: var(--color-accent);
    color: var(--color-on-accent);
    cursor: default;
  }

  .step:disabled,
  .rest:disabled {
    cursor: default;
    opacity: 0.55;
  }

  .step:focus-visible,
  .rest:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .error {
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
