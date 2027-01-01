<!-- Hộp «Ghi lần đăng», «Bổ sung bản đã đăng», «Xác nhận sẵn sàng đăng» (phiếu P-B73; A26 `.dlg2.wide`),
     sửa và bỏ lần ghi nhầm (phiếu P-F57). Chỉ nhận
     dữ liệu qua props nên mở được từ Soạn thảo với Chương điền sẵn. Nơi dùng gắn hộp khi mở, gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { chapterName, choiceLabel, shortDay } from "./labels";
  import {
    canConfirm,
    defaultTarget,
    formatDay,
    nextRecordKind,
    parseDay,
    localDay,
    updatedRecord,
    versionNo,
    type ProgressAction,
    type ProgressData,
  } from "./progress";
  import {
    recordChoices,
    savedAfter,
    suggestedChoice,
    UNKNOWN_REVISION,
    type RecordChoice,
  } from "./record-choice";
  import type { RecordDialogMode } from "./rows";

  interface Props {
    mode: RecordDialogMode;
    data: ProgressData;
    // Hộp đã đóng hẳn và focus đã về nơi mở; `action` là `null` khi tác giả hủy.
    onclosed: (action: ProgressAction | null) => void;
  }

  let { mode, data, onclosed }: Props = $props();

  // Hộp gắn lại mỗi lần mở, nên chỉ đọc điều điền sẵn một lần.
  const start = untrack(() => mode);
  // Lần đăng đã có, khi hộp làm việc trên nó.
  const bound = "record" in start ? start.record : null;
  const editing = start.kind === "record" || start.kind === "edit";

  let open = $state(true);
  let chapterId = $state(
    bound?.chapter_id ?? ("record" in start ? "" : (start.chapter_id ?? "")),
  );
  const chapter = $derived(
    data.chapters.find((item) => item.chapter_id === chapterId),
  );
  // Bản tác giả tự chọn; chưa chọn thì theo ngày đăng.
  let picked = $state<string | null>(
    start.kind === "edit"
      ? (start.record.revision_id ?? UNKNOWN_REVISION)
      : null,
  );
  let targetId = $state(
    untrack(
      () =>
        bound?.target_id ??
        ((start.kind === "record" && start.target_id) ||
          (defaultTarget(data.targets)?.target_id ?? "")),
    ),
  );
  const firstDay = formatDay(bound?.published_utc_ms ?? Date.now());
  const firstLink = (start.kind === "edit" && bound?.published_link) || "";
  let day = $state(firstDay);
  let link = $state(firstLink);
  // Chỉ báo lỗi ngày sau lần bấm ghi đầu tiên.
  let tried = $state(false);
  let root: HTMLDivElement;
  let dayField = $state<HTMLDivElement>();
  let action: ProgressAction | null = null;

  askAboutForm({
    open: () => open,
    dirty: () => retyped(day, firstDay) || retyped(link, firstLink),
    discard: () => (open = false),
  });

  const dayResult = $derived(parseDay(day, new Date()));
  const dayError = $derived(
    tried && dayResult.kind !== "ok"
      ? t(`progress.dialog.day_${dayResult.kind}`)
      : undefined,
  );
  const publishedMs = $derived(
    dayResult.kind === "ok" ? dayResult.utc_ms : Date.now(),
  );
  const choices = $derived.by((): readonly RecordChoice[] => {
    if (!chapter) return [];
    if (start.kind === "confirm")
      return chapter.revisions
        .filter(
          (r) =>
            r.pickable !== false && canConfirm(data, chapterId, r.revision_id),
        )
        .toReversed()
        .map((r) => ({ ...r, saved_utc_ms: null, confirmed: false }));
    const known = recordChoices(data, chapter, targetId);
    const current = bound?.revision_id ?? null;
    const number = versionNo(chapter, current);
    // Bản đang gắn có thể không nằm trong các mốc để chọn.
    return current === null ||
      number === null ||
      known.some((item) => item.revision_id === current)
      ? known
      : [
          {
            revision_id: current,
            version_no: number,
            saved_utc_ms: null,
            confirmed: false,
          },
          ...known,
        ];
  });
  const suggested = $derived(
    start.kind === "confirm"
      ? choices[0]?.revision_id
      : (suggestedChoice(choices, publishedMs)?.revision_id ??
          (editing ? UNKNOWN_REVISION : choices[0]?.revision_id)),
  );
  const revisionId = $derived(picked ?? suggested ?? UNKNOWN_REVISION);
  const revisions = $derived([
    ...choices.map((item) => ({
      value: item.revision_id,
      label: choiceLabel(item),
    })),
    ...(editing && chapter
      ? [{ value: UNKNOWN_REVISION, label: t("progress.dialog.unknown") }]
      : []),
  ]);
  const lateChoice = $derived(
    choices.some(
      (item) =>
        item.revision_id === revisionId && savedAfter(item, publishedMs),
    ),
  );
  // Chương còn đang đăng ở nơi này: nói rõ lần ghi mới là bản cập nhật.
  const already = $derived(
    start.kind === "record" && chapter
      ? updatedRecord(data, chapterId, targetId, publishedMs)
      : null,
  );
  const alreadyNumber = $derived(
    chapter && already ? versionNo(chapter, already.revision_id) : null,
  );
  const targets = $derived(
    data.targets
      .filter((t) => !data.connected || bound !== null || t.is_default)
      .map(({ target_id, name }) => ({
        value: target_id,
        label: name,
      })),
  );
  const targetName = $derived(
    targets.find((item) => item.value === targetId)?.label ?? "",
  );
  const ready = $derived(
    chapter !== undefined &&
      (start.kind === "void" ||
        revisions.some((r) => r.value === revisionId)) &&
      targetName !== "",
  );

  function buildAction(): ProgressAction | null {
    if (bound) {
      const { publication_id } = bound;
      if (start.kind === "void")
        return { kind: "void", chapter_id: chapterId, publication_id };
      if (start.kind === "bind")
        return {
          kind: "bind",
          chapter_id: chapterId,
          publication_id,
          revision_id: revisionId,
        };
      const next = parseDay(day, new Date());
      if (next.kind !== "ok") return null;
      const revision = revisionId || null;
      return {
        kind: "update",
        chapter_id: chapterId,
        publication_id,
        published_link: link.trim() || null,
        // Ngày không đổi thì không gửi, để giữ đúng giờ và múi giờ lúc ghi.
        ...(formatDay(next.utc_ms) !== firstDay && {
          date: {
            published_utc_ms: next.utc_ms,
            tz_offset_min: -new Date(next.utc_ms).getTimezoneOffset(),
          },
        }),
        ...(revision !== bound.revision_id && { revision_id: revision }),
      };
    }
    const newId = globalThis.crypto.randomUUID();
    if (start.kind === "confirm")
      return {
        kind: "confirm",
        readiness: {
          progress_id: newId,
          chapter_id: chapterId,
          target_id: targetId,
          revision_id: revisionId,
        },
      };
    // Tính lại theo giờ lúc bấm, phòng hộp mở qua nửa đêm.
    const result = parseDay(day, new Date());
    if (result.kind !== "ok") return null;
    return {
      kind: "record",
      record: {
        publication_id: newId,
        chapter_id: chapterId,
        target_id: targetId,
        language_tag: data.language_tag,
        ...(data.connected
          ? {
              record_kind: "publish" as const,
              replaces_publication_id: null,
            }
          : nextRecordKind(data, chapterId, targetId, result.utc_ms)),
        published_utc_ms: result.utc_ms,
        local_day: localDay(result.utc_ms),
        tz_offset_min: -new Date(result.utc_ms).getTimezoneOffset(),
        published_link: link.trim() || null,
        revision_id: revisionId || null,
      },
    };
  }

  function submit(): void {
    if (!open || !ready) return;
    tried = true;
    action = buildAction();
    // Sửa mà không đổi gì thì đóng như Hủy.
    const unchanged =
      action?.kind === "update" &&
      !action.date &&
      action.revision_id === undefined &&
      action.published_link === (bound?.published_link ?? null);
    if (action) open = false;
    if (unchanged) action = null;
    if (!open) return;
    void tick().then(() => dayField?.querySelector("input")?.focus());
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    submit();
  }

  onMount(() => {
    // `Dialog` trả focus về nơi mở trong lượt xử lý `close`. Chờ hết lượt đó rồi mới báo, để thông báo có Hoàn tác
    // nhớ đúng nơi mở.
    const onClose = () => globalThis.setTimeout(() => onclosed(action));
    root.addEventListener("close", onClose, true);
    return () => root.removeEventListener("close", onClose, true);
  });
</script>

{#snippet fixed(label: string, value: string)}
  <div class="row">
    <span class="label">{label}</span>
    <span class="fixed">{value}</span>
  </div>
{/snippet}

{#snippet choice(
  label: string,
  options: readonly { value: string; label: string }[],
  value: string,
  onchange: (value: string) => void,
)}
  {#if usesDropdown(options.length)}
    <Dropdown {label} {options} {value} {onchange} />
  {:else}
    <div class="row">
      <span class="label" aria-hidden="true">{label}</span>
      <span><SegmentedControl {label} {options} {value} {onchange} /></span>
    </div>
  {/if}
{/snippet}

<div bind:this={root}>
  <Dialog
    bind:open
    title={t(`progress.dialog.title_${start.kind}`)}
    size="preview"
  >
    <div class="content">
      <p class="note">
        {t("progress.dialog.crumb", { story: data.story_title })}
      </p>
      {#if start.kind === "record"}
        <Dropdown
          label={t("progress.dialog.chapter")}
          options={data.chapters.map((item) => ({
            value: item.chapter_id,
            label: chapterName(item),
          }))}
          bind:value={chapterId}
          onchange={() => (picked = null)}
        />
        {#if already}
          {@const day = shortDay(already.published_utc_ms)}
          <p class="note" role="status">
            {alreadyNumber
              ? t("progress.dialog.already", { number: alreadyNumber, day })
              : t("progress.dialog.already_unbound", { day })}
          </p>
        {/if}
      {:else if chapter}
        {@render fixed(t("progress.dialog.chapter"), chapterName(chapter))}
      {/if}
      {#if start.kind === "void"}
        {@render fixed(
          t("progress.dialog.revision"),
          revisions.find((r) => r.value === (bound?.revision_id ?? ""))
            ?.label ?? t("progress.dialog.unknown"),
        )}
      {:else if start.kind !== "confirm" && revisions.length > 0}
        <Dropdown
          label={t("progress.dialog.revision")}
          options={revisions}
          value={revisionId}
          onchange={(value: string) => (picked = value)}
        />
        {#if choices.length === 0}
          <p class="note" role="status">{t("progress.dialog.no_revision")}</p>
        {/if}
        {#if lateChoice}
          <p class="note" role="status">
            {t("progress.dialog.saved_after", { day: shortDay(publishedMs) })}
          </p>
        {/if}
      {:else if revisions.length > 0}
        {@render choice(
          t("progress.dialog.revision"),
          revisions,
          revisionId,
          (value) => (picked = value),
        )}
      {:else if chapter}
        <p class="note" role="status">{t("progress.dialog.no_revision")}</p>
      {/if}
      {#if bound || targets.length === 1}
        {@render fixed(t("progress.dialog.target"), targetName)}
        {#if bound && start.kind !== "edit"}
          {@render fixed(t("progress.dialog.day"), day)}
        {/if}
      {:else}
        {@render choice(
          t("progress.dialog.target"),
          targets,
          targetId,
          (value) => (targetId = value),
        )}
      {/if}
      {#if editing}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="fields" {onkeydown}>
          <div bind:this={dayField}>
            <TextField
              label={t("progress.dialog.day")}
              bind:value={day}
              error={dayError}
              required
            />
          </div>
          <TextField label={t("progress.dialog.link")} bind:value={link} />
        </div>
      {/if}
      <p class="note">
        {t(`progress.dialog.note_${start.kind}`)}
      </p>
    </div>
    {#snippet footer()}
      <Button
        label={t("progress.dialog.cancel")}
        onclick={() => (open = false)}
      />
      <Button
        label={t(`progress.dialog.submit_${start.kind}`)}
        variant="primary"
        disabled={!ready}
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
    gap: var(--space-3);
  }

  .content {
    align-items: flex-start;
  }

  .fields {
    align-self: stretch;
  }

  /* A26 `.frow`: nhãn 110 px bên trái, ở đây lấy 1,5 lần `--space-8`. */
  .row {
    display: grid;
    align-self: stretch;
    grid-template-columns: calc(var(--space-8) * 1.5) minmax(0, 1fr);
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--control-height);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .label,
  .note {
    color: var(--color-text-muted);
  }

  .fixed {
    font-weight: var(--font-weight-strong);
    overflow-wrap: anywhere;
  }

  .note {
    margin: 0;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
