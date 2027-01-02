<!-- Lưu trữ Chương, bản thảo và cả Quyển trên kho thật (phiếu P-E33; A20 mục 1). `App.svelte` đặt cạnh trang Truyện và
     trang Quyển rồi gọi `archive`. Ghi ngay khi không có gì đáng kể đi cùng; còn lại, và khi có lỗi, thì mở hộp. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { SvelteMap, SvelteSet } from "svelte/reactivity";
  import { appCommands } from "../../bridge/app-commands";
  import type { ArchiveRequest } from "../../bridge/archive-request";
  import { t } from "../../i18n/translate";
  import { offerUndo, whileWriting } from "../../shell/structure-undo";
  import { showToast } from "../../shell/toast";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { countAll, type CommandOutcome } from "./archive";
  import GroupList from "./GroupList.svelte";
  import { volumeShort, withAttached } from "./labels";
  import {
    attachedCount,
    doneText,
    groupsOf,
    linesOf,
    nameOf,
    needsReview,
    newAttempt,
    readInto,
    storyName,
    surelyRefused,
    undoArchive,
    undoneText,
    writeArchive,
    type Attempt,
    type Seen,
  } from "./live-archive";
  import PreviewDialog from "./PreviewDialog.svelte";
  import { errorCode, errorText, isChanged } from "./vault-restore";

  interface Box {
    readonly attempt: Attempt;
    // Lượt ghi thẳng đã lỗi trước khi mở hộp.
    readonly failure: string | null;
    readonly close: () => void;
  }

  const app = appCommands();
  // Mục đang có một lượt chạy: bấm thêm lần nữa không phải là ý định mới.
  const working = new SvelteSet<string>();
  // Lượt ghi chưa rõ kết quả; bấm Lưu trữ lại đúng mục đó thì gửi lại cùng `op_id`.
  const unsure = new SvelteMap<string, Attempt>();
  let queue: Promise<void> = Promise.resolve();
  let mounted = true;

  let box = $state.raw<Box | null>(null);
  let seen = $state.raw<Seen | null>(null);
  let hideTurns = $state(false);
  let readError = $state<string | null>(null);

  onMount(() => () => (mounted = false));

  export function archive(request: ArchiveRequest): void {
    if (working.has(request.id) || app.readOnly()) return;
    working.add(request.id);
    // Lần lượt: hộp của mục trước phải đóng rồi mới tới mục sau.
    const turn = queue
      .then(() => run(unsure.get(request.id) ?? newAttempt(request)))
      .finally(() => working.delete(request.id));
    // Lượt trước hỏng ngoài dự tính vẫn hiện ở chẩn đoán, nhưng không chặn lượt sau.
    queue = turn.catch(() => undefined);
  }

  async function run(attempt: Attempt): Promise<void> {
    const { request } = attempt;
    if (!attempt.seen && request.kind !== "volume") {
      try {
        await whileWriting(readInto(app, attempt));
      } catch (error) {
        if (isChanged(error)) await refused(attempt, error);
        else if (mounted) await openBox(attempt, null, errorText(error));
        return;
      }
    }
    if (!attempt.seen || needsReview(attempt.seen)) {
      // Rời trang trước khi thấy hộp thì coi như chưa đồng ý.
      if (mounted) await openBox(attempt, null, null);
      return;
    }
    const outcome = await whileWriting(write(attempt));
    if ("archived" in outcome) await finish(attempt, outcome.archived);
    else if (surelyRefused(outcome.error) || !mounted)
      await refused(attempt, outcome.error);
    else await openBox(attempt, errorText(outcome.error), null);
  }

  async function write(
    attempt: Attempt,
  ): Promise<{ archived: boolean } | { error: unknown }> {
    const { id } = attempt.request;
    try {
      const archived = await writeArchive(app, attempt);
      unsure.delete(id);
      return { archived };
    } catch (error) {
      if (surelyRefused(error)) unsure.delete(id);
      else unsure.set(id, attempt);
      return { error };
    }
  }

  // Báo đúng một lần cho mỗi lượt ghi xong, kể cả khi đã rời trang.
  async function finish(attempt: Attempt, archived: boolean): Promise<void> {
    const { request } = attempt;
    const { id, onarchived, onundone } = request;
    const view = archived
      ? () =>
          app.navigate({
            page: "feature",
            id: "archive",
            params: new URLSearchParams({ focus: id }),
          })
      : null;
    const onview = view ? { onview: view } : {};
    const send = undoArchive(app, attempt, archived);
    offerUndo(
      { story: request.story.id, inLibrary: false },
      { message: doneText(attempt, archived), ...onview },
      async (again) => {
        try {
          await send();
        } catch (error) {
          if (isChanged(error)) {
            showToast({
              message: t("archive.toast.undo_elsewhere"),
              ...onview,
            });
            return;
          }
          again({
            message: t("archive.toast.archive_undo_failed", {
              name: nameOf(attempt),
              reason: errorText(error),
            }),
          });
          // Lượt hoàn tác lỗi có thể đã tới kho, nên trang đọc lại mà không chờ bấm lần nữa.
          await request.refresh();
          return;
        }
        showToast({ message: undoneText(attempt) });
        await onundone();
      },
      [id],
    );
    await onarchived({ archived, count: attachedCount(attempt.seen), view });
  }

  // Không ghi được và không còn hộp để báo.
  async function refused(attempt: Attempt, error: unknown): Promise<void> {
    const name = nameOf(attempt);
    showToast({
      message: isChanged(error)
        ? t("archive.toast.archive_changed", { name })
        : errorCode(error) === "conflict.edit_rights"
          ? t("archive.toast.archive_editing", { name })
          : t("archive.toast.archive_failed", {
              name,
              reason: errorText(error),
            }),
    });
    await attempt.request.refresh();
  }

  // Việc của lượt vừa ghi: hộp gọi đúng một lần khi đã đóng, hoặc ngay khi trang bị gỡ trước lúc hộp kịp đóng.
  let after: (() => Promise<void>) | null = null;
  let settled: Promise<void> | null = null;

  async function openBox(
    attempt: Attempt,
    failure: string | null,
    unread: string | null,
  ): Promise<void> {
    after = null;
    settled = null;
    seen = attempt.seen;
    hideTurns = attempt.hideTurns ?? false;
    readError = unread;
    await new Promise<void>((close) => {
      box = { attempt, failure, close };
      if (!seen && unread === null) void read(attempt);
    });
    // `ondone` chạy ngay sau `onclosed` nên lúc này đã có kết quả.
    if (settled) await (settled as Promise<void>);
    // Lượt ghi lỗi có thể đã tới kho, nên đóng hộp thì đọc lại.
    else if (unsure.has(attempt.request.id)) await attempt.request.refresh();
  }

  async function read(attempt: Attempt): Promise<void> {
    readError = null;
    try {
      await readInto(app, attempt);
      if (box?.attempt !== attempt) return;
      hideTurns = attempt.hideTurns ?? false;
      seen = attempt.seen;
    } catch (error) {
      if (box?.attempt === attempt) readError = errorText(error);
    }
  }

  async function submit(attempt: Attempt): Promise<CommandOutcome> {
    const outcome = await write(attempt);
    if ("archived" in outcome) after = () => finish(attempt, outcome.archived);
    else if (surelyRefused(outcome.error) || !mounted)
      after = () => refused(attempt, outcome.error);
    else return { kind: "busy", message: errorText(outcome.error) };
    // Hộp đóng rồi `after` mới báo, kể cả khi lõi từ chối.
    return { kind: "done", undo: null };
  }

  function closed({ close }: Box): void {
    box = null;
    close();
  }

  const empties = (now: Seen | null): boolean =>
    now?.preview.item_kind === "volume" &&
    now.preview.outcome === "delete_empty";

  function titleOf(attempt: Attempt, now: Seen | null): string {
    const name = withAttached(
      nameOf({ ...attempt, seen: now }),
      attachedCount(now),
    );
    return t(`archive.preview.${empties(now) ? "delete" : "archive"}_title`, {
      name,
    });
  }

  function primaryOf({ request }: Attempt, now: Seen | null): string {
    if (empties(now)) return t("archive.volume.delete");
    const count = attachedCount(now);
    if (count > 0)
      return t("archive.preview.archive_submit", { count: count + 1 });
    return t(
      request.kind === "volume"
        ? "archive.preview.archive_one"
        : "archive.chapter.archive",
    );
  }

  function leadOf({ request }: Attempt, now: Seen): string {
    const story = storyName(request);
    if (empties(now)) return t("archive.preview.empty_lead");
    if (request.kind !== "volume")
      return t("archive.preview.archive_lead", {
        volume: request.volume ? volumeShort(request.volume.number) : story,
      });
    return t(
      countAll(groupsOf(now)) > 0
        ? "archive.preview.volume_lead"
        : "archive.preview.volume_lead_alone",
      { story },
    );
  }

  function noteOf({ request }: Attempt, now: Seen): string {
    if (empties(now)) return "";
    if (request.kind === "volume") return t("archive.preview.volume_note");
    return [
      ...(now.timeline ? [t("archive.preview.chapter_note_timeline")] : []),
      ...(now.wiki ? [t("archive.preview.chapter_note_wiki")] : []),
    ].join(" ");
  }

  function crumbOf({ request }: Attempt): string {
    const { kind, number, volume } = request;
    const at = kind === "volume" ? number : (volume?.number ?? null);
    return t("archive.crumb.volume", {
      story: storyName(request),
      volume: at === null ? t("archive.place.outside_volume") : volumeShort(at),
    });
  }
</script>

{#if box}
  {@const shown = box}
  {@const { attempt } = shown}
  <PreviewDialog
    title={titleOf(attempt, seen)}
    crumb={crumbOf(attempt)}
    primary={primaryOf(attempt, seen)}
    danger={empties(seen)}
    disabled={seen === null}
    initialFailure={shown.failure}
    onopened={() => undefined}
    onsubmit={() => submit(attempt)}
    onclosed={() => closed(shown)}
    ondone={() => (settled = after?.() ?? null)}
  >
    {#if readError !== null}
      <div class="unread" role="alert">
        <p>{t("archive.preview.read_failed", { reason: readError })}</p>
        <Button
          label={t("shell.vault.retry")}
          onclick={() => void read(attempt)}
        />
      </div>
    {:else if seen === null}
      <LoadingState />
    {:else if needsReview(seen)}
      {@const lines = linesOf(seen)}
      {@const note = noteOf(attempt, seen)}
      <p>{leadOf(attempt, seen)}</p>
      {#if lines.length > 0}<GroupList {lines} />{/if}
      {#if note}<p class="note">{note}</p>{/if}
      {#if seen.turns}
        <div class="turns" data-archive-turns>
          <p>{t("archive.turns.line", { count: seen.turns.count })}</p>
          <Checkbox
            label={t("archive.turns.hide")}
            bind:checked={hideTurns}
            onchange={(checked: boolean) => (attempt.hideTurns = checked)}
          />
        </div>
      {/if}
    {/if}
  </PreviewDialog>
{/if}

<style>
  .turns {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .unread {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
</style>
