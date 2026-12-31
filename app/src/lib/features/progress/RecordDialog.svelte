<!-- Hộp «Ghi lần đăng», «Bổ sung bản đã đăng» và «Xác nhận sẵn sàng đăng» (phiếu P-B73; A26 `.dlg2.wide`). Chỉ nhận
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
  import { holdUnsaved } from "../../workspace/unsaved-entry.svelte";
  import { chapterName } from "./labels";
  import {
    canConfirm,
    defaultTarget,
    formatDay,
    nextRecordKind,
    parseDay,
    localDay,
    type ProgressAction,
    type ProgressData,
  } from "./progress";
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
  const bound = start.kind === "bind" ? start.record : null;

  let open = $state(true);
  let chapterId = $state(
    bound?.chapter_id ??
      (start.kind === "bind" ? "" : (start.chapter_id ?? "")),
  );
  const chapter = $derived(
    data.chapters.find((item) => item.chapter_id === chapterId),
  );
  const newest = () =>
    chapter?.revisions.findLast((r) => r.pickable !== false)?.revision_id ?? "";
  let revisionId = $state(
    untrack(() => (start.kind === "record" && start.revision_id) || newest()),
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
  let day = $state(firstDay);
  let link = $state("");
  // Chỉ báo lỗi ngày sau lần bấm ghi đầu tiên.
  let tried = $state(false);
  let root: HTMLDivElement;
  let dayField = $state<HTMLDivElement>();
  let action: ProgressAction | null = null;

  const dayResult = $derived(parseDay(day, new Date()));
  const dayError = $derived(
    tried && dayResult.kind !== "ok"
      ? t(`progress.dialog.day_${dayResult.kind}`)
      : undefined,
  );
  const revisions = $derived(
    (chapter?.revisions ?? [])
      .filter(
        (r) =>
          r.pickable !== false &&
          (start.kind !== "confirm" ||
            canConfirm(data, chapterId, r.revision_id)),
      )
      .toReversed()
      .map((item) => ({
        value: item.revision_id,
        label: t("progress.version", { number: item.version_no }),
      })),
  );
  const targets = $derived(
    data.targets
      .filter((t) => !data.connected || start.kind === "bind" || t.is_default)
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
      revisions.some((r) => r.value === revisionId) &&
      targetName !== "",
  );

  // Khác giá trị điền sẵn mới là có việc chưa lưu.
  const first = untrack(() => ({ chapterId, revisionId, targetId }));
  holdUnsaved({
    unsaved: () =>
      open &&
      (link.trim() !== "" ||
        day.trim() !== firstDay ||
        chapterId !== first.chapterId ||
        revisionId !== first.revisionId ||
        targetId !== first.targetId),
    discard: () => (open = false),
  });

  function buildAction(): ProgressAction | null {
    if (bound)
      return {
        kind: "bind",
        chapter_id: chapterId,
        publication_id: bound.publication_id,
        revision_id: revisionId,
      };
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
        revision_id: revisionId,
      },
    };
  }

  function submit(): void {
    if (!open || !ready) return;
    tried = true;
    action = buildAction();
    if (action) open = false;
    else void tick().then(() => dayField?.querySelector("input")?.focus());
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
          onchange={() => (revisionId = newest())}
        />
      {:else if chapter}
        {@render fixed(t("progress.dialog.chapter"), chapterName(chapter))}
      {/if}
      {#if revisions.length > 0}
        {@render choice(
          t("progress.dialog.revision"),
          revisions,
          revisionId,
          (value) => (revisionId = value),
        )}
      {:else if chapter}
        <p class="note" role="status">{t("progress.dialog.no_revision")}</p>
      {/if}
      {#if bound}
        {@render fixed(t("progress.dialog.target"), targetName)}
        {@render fixed(t("progress.dialog.day"), day)}
      {:else}
        {@render choice(
          t("progress.dialog.target"),
          targets,
          targetId,
          (value) => (targetId = value),
        )}
      {/if}
      {#if start.kind === "record"}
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
