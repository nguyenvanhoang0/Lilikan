<!-- Hộp «Ghi nhiều Chương đã đăng» (phiếu P-F57 ca 4): từ Chương đến Chương, một ngày chung hoặc ngày đầu kèm nhịp,
     xem trước bản của từng Chương. Nơi dùng gắn hộp khi mở, gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Pagination from "../../ui/basic/Pagination.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { chapterName, choiceLabel } from "./labels";
  import {
    defaultTarget,
    formatDay,
    localDay,
    PAGE_SIZE,
    parseDay,
    type ProgressAction,
    type ProgressData,
    type PublicationRecord,
  } from "./progress";
  import {
    recordChoices,
    suggestedChoice,
    UNKNOWN_REVISION,
  } from "./record-choice";
  import { manyRange, paceDay, parsePace } from "./record-many";

  interface Props {
    data: ProgressData;
    // Hộp đã đóng hẳn và focus đã về nơi mở; `null` khi tác giả hủy.
    onclosed: (action: ProgressAction | null) => void;
  }

  let { data, onclosed }: Props = $props();

  let open = $state(true);
  let fromId = $state("");
  let toId = $state("");
  const firstDay = formatDay(Date.now());
  let day = $state(firstDay);
  let spread = $state<"same" | "paced">("same");
  let paceText = $state("1");
  // Bản tác giả tự chọn cho từng Chương; chưa chọn thì theo ngày đăng của Chương đó.
  let picked = $state.raw<Readonly<Record<string, string>>>({});
  let page = $state(1);
  let tried = $state(false);
  let root: HTMLDivElement;
  let fields = $state<HTMLDivElement>();
  let action: ProgressAction | null = null;

  askAboutForm({
    open: () => open,
    dirty: () => retyped(day, firstDay) || retyped(paceText, "1"),
    discard: () => (open = false),
  });

  // Lõi chỉ nhận nơi mặc định (P-G64 mở nhiều nơi).
  const target = untrack(() => defaultTarget(data.targets));
  const chapters = $derived(
    data.chapters.map((item) => ({
      value: item.chapter_id,
      label: chapterName(item),
    })),
  );
  const range = $derived(
    manyRange(data, fromId, toId, target?.target_id ?? ""),
  );

  function plan(now: Date) {
    const first = parseDay(day, now);
    const pace = spread === "same" ? 0 : parsePace(paceText);
    const rows = range.items.map((chapter, index) => {
      const ms =
        first.kind === "ok" && pace !== null
          ? paceDay(first.utc_ms, pace, index, now)
          : null;
      const choices = recordChoices(data, chapter, target?.target_id ?? "");
      const fitting = ms === null ? null : suggestedChoice(choices, ms);
      return {
        chapter,
        ms,
        choices,
        revision_id:
          picked[chapter.chapter_id] ??
          fitting?.revision_id ??
          UNKNOWN_REVISION,
      };
    });
    return { first, pace, rows };
  }

  const current = $derived(plan(new Date()));
  const dayError = $derived(
    tried && current.first.kind !== "ok"
      ? t(`progress.dialog.day_${current.first.kind}`)
      : undefined,
  );
  const paceError = $derived(
    current.pace === null
      ? tried
        ? t("progress.many.pace_invalid")
        : undefined
      : current.first.kind === "ok" &&
          current.rows.some((item) => item.ms === null)
        ? t("progress.many.pace_future")
        : undefined,
  );
  const pages = $derived(
    Math.max(1, Math.ceil(current.rows.length / PAGE_SIZE)),
  );
  const shownPage = $derived(Math.min(page, pages));
  const shown = $derived(
    current.rows.slice((shownPage - 1) * PAGE_SIZE, shownPage * PAGE_SIZE),
  );

  function pickAll(unknown: boolean): void {
    picked = unknown
      ? Object.fromEntries(
          range.items.map((item) => [item.chapter_id, UNKNOWN_REVISION]),
        )
      : {};
  }

  function submit(): void {
    if (!open || !target || range.items.length === 0) return;
    tried = true;
    // Tính lại theo giờ lúc bấm, phòng hộp mở qua nửa đêm.
    const { rows } = plan(new Date());
    const records = rows.flatMap((item): PublicationRecord[] =>
      item.ms === null
        ? []
        : [
            {
              publication_id: globalThis.crypto.randomUUID(),
              chapter_id: item.chapter.chapter_id,
              target_id: target.target_id,
              language_tag: data.language_tag,
              record_kind: "publish",
              replaces_publication_id: null,
              published_utc_ms: item.ms,
              local_day: localDay(item.ms),
              tz_offset_min: -new Date(item.ms).getTimezoneOffset(),
              published_link: null,
              revision_id: item.revision_id || null,
            },
          ],
    );
    if (records.length === rows.length) {
      action = {
        kind: "record_many",
        batch_id: globalThis.crypto.randomUUID(),
        records,
      };
      open = false;
      return;
    }
    void tick().then(() =>
      fields
        ?.querySelector<HTMLInputElement>('input[aria-invalid="true"]')
        ?.focus(),
    );
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    if (!(event.target instanceof HTMLInputElement)) return;
    event.preventDefault();
    submit();
  }

  onMount(() => {
    const onClose = () => globalThis.setTimeout(() => onclosed(action));
    root.addEventListener("close", onClose, true);
    return () => root.removeEventListener("close", onClose, true);
  });
</script>

<div bind:this={root}>
  <Dialog bind:open title={t("progress.many.title")} size="preview">
    <div class="content">
      <p class="note">
        {t("progress.dialog.crumb", { story: data.story_title })}
      </p>
      <Dropdown
        label={t("progress.many.from")}
        options={chapters}
        bind:value={fromId}
        onchange={() => (page = 1)}
      />
      <Dropdown
        label={t("progress.many.to")}
        options={chapters}
        bind:value={toId}
        onchange={() => (page = 1)}
      />
      <p class="note">
        {t("progress.many.target", { name: target?.name ?? "" })}
      </p>
      <SegmentedControl
        label={t("progress.many.spread")}
        options={[
          { value: "same", label: t("progress.many.same") },
          { value: "paced", label: t("progress.many.paced") },
        ]}
        value={spread}
        onchange={(value: string) => (spread = value as typeof spread)}
      />
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="fields" bind:this={fields} {onkeydown}>
        <TextField
          label={t(
            spread === "same" ? "progress.dialog.day" : "progress.many.first",
          )}
          bind:value={day}
          error={dayError}
          required
        />
        {#if spread === "paced"}
          <TextField
            label={t("progress.many.pace")}
            bind:value={paceText}
            error={paceError}
            required
          />
        {/if}
      </div>
      {#if range.recorded.length > 0}
        <p class="note" role="status">
          {t("progress.many.recorded", {
            target: target?.name ?? "",
            names: range.recorded.map(chapterName).join(", "),
          })}
        </p>
      {/if}
      {#if current.rows.length > 0}
        <div class="bulk">
          <Button
            label={t("progress.many.by_day")}
            onclick={() => pickAll(false)}
          />
          <Button
            label={t("progress.many.all_unknown")}
            onclick={() => pickAll(true)}
          />
        </div>
        <ul aria-label={t("progress.many.preview")}>
          {#each shown as row (row.chapter.chapter_id)}
            <li>
              <span class="name">{chapterName(row.chapter)}</span>
              <span class="day">
                {row.ms === null ? "" : formatDay(row.ms)}
              </span>
              <Dropdown
                label={t("progress.many.version_of", {
                  name: chapterName(row.chapter),
                })}
                variant="field"
                options={[
                  ...row.choices.map((item) => ({
                    value: item.revision_id,
                    label: choiceLabel(item),
                  })),
                  {
                    value: UNKNOWN_REVISION,
                    label: t("progress.dialog.unknown"),
                  },
                ]}
                value={row.revision_id}
                onchange={(value: string) =>
                  (picked = { ...picked, [row.chapter.chapter_id]: value })}
              />
            </li>
          {/each}
        </ul>
        {#if pages > 1}
          <Pagination
            label={t("progress.many.pages")}
            summary={t("progress.count.page", {
              count: current.rows.length,
              size: PAGE_SIZE,
            })}
            page={shownPage}
            {pages}
            onchange={(next: number) => (page = next)}
          />
        {/if}
      {/if}
    </div>
    {#snippet footer()}
      <Button
        label={t("progress.dialog.cancel")}
        onclick={() => (open = false)}
      />
      <Button
        label={t("progress.many.submit", { count: current.rows.length })}
        variant="primary"
        disabled={current.rows.length === 0}
        onclick={submit}
      />
    {/snippet}
  </Dialog>
</div>

<style>
  .content,
  .fields {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
  }

  .fields {
    align-self: stretch;
    align-items: stretch;
  }

  .bulk {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  ul {
    align-self: stretch;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
    align-items: center;
    gap: var(--space-3);
    padding-block: var(--space-1);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .name {
    overflow-wrap: anywhere;
  }

  .day,
  .note {
    color: var(--color-text-muted);
  }

  .note {
    margin: 0;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }
</style>
