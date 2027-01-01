<!-- Trang Tiến độ của Truyện (phiếu P-B73; A26 mục 1): Theo Chương, Kho sẵn sàng, Lần đăng. Màn chỉ nhận dữ liệu
     và hàm gửi qua props. Việc ghi hiện ngay với dấu «Đang ghi» và chỉ gửi khi thông báo có Hoàn tác đóng lại, vì
     lõi chỉ ghi thêm lần đăng. -->
<script lang="ts">
  import { type Snippet, flushSync, onDestroy, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import {
    dismissToast,
    showToast,
    type ToastRequest,
  } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Pagination from "../../ui/basic/Pagination.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Tabs from "../../ui/basic/Tabs.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { chapterName, languageName, recordLabel, volumeName } from "./labels";
  import {
    ALL,
    canConfirm,
    applyAction,
    chapterMatches,
    changedSince,
    chaptersOfAction,
    chapterLabels,
    chapterStatus,
    formatDay,
    isUpdate,
    isUpdateRecord,
    levelCounts,
    LEVELS,
    newestFirst,
    NO_FILTER,
    NO_VOLUME,
    PAGE_SIZE,
    recordChapter,
    recordRevision,
    untargetedMark,
    versionNo,
    type ProgressAction,
    type ProgressChapter,
    type ProgressData,
    type ProgressFilter,
    type ProgressTab,
    type PublicationRecord,
    type Readiness,
    type UntargetedMark,
  } from "./progress";
  import ProgressRow from "./ProgressRow.svelte";
  import RecordDialog from "./RecordDialog.svelte";
  import RecordManyDialog from "./RecordManyDialog.svelte";
  import type { RecordDialogMode, RowView } from "./rows";
  import { pageMemory } from "./page-memory";

  // Hàng kèm hộp mà nút việc của hàng mở.
  type Row = RowView & {
    readonly chapter: ProgressChapter;
    readonly opens: RecordDialogMode;
    readonly ready: Readiness | null;
    readonly untargeted: UntargetedMark | null;
  };

  interface Props {
    warning?: Snippet;
    blocked?: boolean;
    onadd?: () => void;
    // Mở hộp «Nơi đăng»; việc đang chờ Hoàn tác được gửi đi trước.
    ontargets?: () => void;
    data: ProgressData;
    situation: ViewState;
    initialFilter?: ProgressFilter;
    // Gửi một việc ghi; xong khi `data` đã có việc đó.
    // Chụp yêu cầu trước khoảng Hoàn tác. Màn mẫu chỉ cần onsend.
    capture?: (action: ProgressAction) => () => Promise<void>;
    onsend?: (action: ProgressAction) => Promise<void>;
    onretry: () => void;
    // Về trang Truyện.
    onstory: () => void;
    // Nằm trong hàng tab của trang Truyện: tên Truyện và lối về đã ở trên (phiếu P-F18).
    embedded?: boolean;
    // Lần ghi vừa bị lỗi: các Chương của nó và chữ của nút đi tiếp.
    failure?: { readonly chapters: readonly string[]; readonly label: string };
    // Khóa để nhớ danh sách và bộ lọc trong phiên; bỏ trống thì không nhớ.
    memoryKey?: string;
  }

  let {
    warning,
    blocked = false,
    onadd,
    ontargets,
    data,
    situation,
    initialFilter = NO_FILTER,
    capture,
    onsend,
    onretry,
    onstory,
    embedded = false,
    failure,
    memoryKey,
  }: Props = $props();

  const TABS: readonly ProgressTab[] = ["chapters", "stock", "records"];

  const kept = untrack(() => memoryKey && pageMemory.get(memoryKey));
  let tab = $state<ProgressTab>(kept ? kept.tab : "chapters");
  let filter = $state.raw(kept ? kept.filter : untrack(() => initialFilter));
  $effect(() => {
    if (memoryKey) pageMemory.set(memoryKey, { tab, filter });
  });
  let page = $state(1);
  let openKey = $state<string | null>(null);
  let dialog = $state.raw<RecordDialogMode | null>(null);
  let many = $state(false);
  let heading = $state<HTMLHeadingElement>();
  let recordSlot = $state<HTMLSpanElement>();
  // Các hàng đang vẽ, theo khóa.
  const rowNodes = $state<Record<string, { focusAction: () => void } | null>>(
    {},
  );
  // Các việc đã hiện trên màn mà chưa gửi xong, theo thứ tự ghi.
  let pending = $state.raw<readonly ProgressAction[]>([]);
  let toast: ToastRequest | null = null;

  const view = $derived(pending.reduce(applyAction, data));
  const readOnly = $derived(situation === "read_only");
  const publishing = $derived(situation !== "off");
  const listed = $derived(
    situation !== "loading" && situation !== "busy" && situation !== "locked",
  );
  const canRecord = $derived(
    listed &&
      !blocked &&
      !readOnly &&
      view.chapters.length > 0 &&
      view.targets.length > 0,
  );

  const volumeOptions = $derived([
    { value: ALL, label: t("progress.filter.any_volume") },
    ...view.volumes.map(({ volume_id }) => ({
      value: volume_id,
      label: volumeName(view.volumes, volume_id),
    })),
    ...(view.chapters.some((item) => item.volume_id === null)
      ? [{ value: NO_VOLUME, label: t("progress.no_volume") }]
      : []),
  ]);
  const stageOptions = $derived([
    { value: ALL, label: t("progress.filter.any_stage") },
    ...view.enabled_stages.map((stage) => ({
      value: stage,
      label: t(`progress.stage.${stage}`),
    })),
  ]);
  const targetOptions = $derived([
    { value: ALL, label: t("progress.filter.any_target") },
    ...view.targets.map(({ target_id, name }) => ({
      value: target_id,
      label: name,
    })),
  ]);

  const rows = $derived(
    tab === "chapters"
      ? chapterRows()
      : tab === "stock"
        ? stockRows()
        : recordRows(),
  );
  // Danh sách còn hàng khi bỏ lọc hay không, để chọn đúng câu lúc trống.
  const hasAny = $derived(
    tab === "chapters"
      ? view.chapters.length > 0
      : tab === "stock"
        ? view.readiness.length > 0
        : view.records.length > 0,
  );
  const pages = $derived(Math.max(1, Math.ceil(rows.length / PAGE_SIZE)));
  const current = $derived(Math.min(page, pages));
  const shown = $derived(
    rows.slice((current - 1) * PAGE_SIZE, current * PAGE_SIZE),
  );
  // Các hàng cùng nhóm đứng liền nhau, nên mỗi nhóm là một danh sách.
  const groups = $derived(
    [...new Set(shown.map((row) => row.group))].map((name) => ({
      name,
      rows: shown.filter((row) => row.group === name),
    })),
  );

  const counts = $derived(levelCounts(view, filter.target));

  const targetName = (id: string): string =>
    view.targets.find((item) => item.target_id === id)?.name ?? "";
  const failedLabel = (chapterId: string): string | undefined =>
    failure?.chapters.includes(chapterId) ? failure.label : undefined;
  // Kho đều đang Sẵn sàng đăng, còn Lần đăng là lịch sử: bộ lọc Nhãn chỉ có ở Theo Chương.
  const matches = (chapter: ProgressChapter, targetId?: string): boolean =>
    chapterMatches(
      view,
      chapter,
      tab === "chapters" ? filter : { ...filter, stage: ALL },
    ) &&
    (targetId === undefined ||
      filter.target === ALL ||
      filter.target === targetId);

  function chapterRows(): Row[] {
    const waiting = new Set(pending.flatMap(chaptersOfAction));
    return view.chapters
      .filter((chapter) => matches(chapter))
      .map((chapter): Row => {
        const { live, ready, untargeted } = chapterStatus(
          view,
          chapter,
          filter.target,
        );
        const { label, mark: shownMark } = chapterLabels(
          view,
          chapter,
          filter.target,
        );
        const newest =
          chapter.revisions.findLast((r) => r.pickable !== false)
            ?.revision_id ?? null;
        const number = versionNo(
          chapter,
          live
            ? live.revision_id
            : (untargeted?.revision_id ?? ready?.revision_id ?? newest),
        );
        const any = view.readiness.find(
          (item) => item.chapter_id === chapter.chapter_id,
        );
        const mark = untargetedMark(view, chapter.chapter_id);
        const next =
          ready && isUpdate(view, ready)
            ? versionNo(chapter, ready.revision_id)
            : null;
        const sub = live
          ? number
            ? next
              ? t("progress.sub.published_update", { number, next })
              : t("progress.sub.published", { number })
            : t("progress.sub.unbound")
          : (untargeted ?? ready) && number
            ? t(`progress.sub.${untargeted?.stage ?? "ready"}`, { number })
            : number
              ? t("progress.version", { number })
              : t("progress.sub.no_revision");
        const line = live
          ? number
            ? t("progress.detail.published", {
                number,
                target: targetName(live.target_id),
              })
            : t("progress.detail.unbound", {
                target: targetName(live.target_id),
              })
          : untargeted
            ? t(`progress.detail.${untargeted.stage}_untargeted`, {
                number: number ?? "",
              })
            : ready
              ? t("progress.detail.ready", {
                  target: targetName(ready.target_id),
                  language: languageName(view.language_tag),
                })
              : newest === null
                ? t("progress.detail.no_revision")
                : label
                  ? t("progress.detail.stage", {
                      stage: t(`progress.stage.${label}`),
                    })
                  : t("progress.detail.unconfirmed");
        return {
          key: chapter.chapter_id,
          chapter,
          ready: any ?? null,
          untargeted: mark,
          name: chapterName(chapter),
          sub,
          place: t("progress.place", {
            volume: volumeName(view.volumes, chapter.volume_id),
            where: languageName(view.language_tag),
          }),
          label: label ? t(`progress.stage.${label}`) : null,
          ...(shownMark ? { mark: t(`progress.stage.${shownMark}`) } : {}),
          tone: "plain",
          pending: waiting.has(chapter.chapter_id),
          failed: failedLabel(chapter.chapter_id),
          action: t("progress.open"),
          detail: {
            crumb: t("progress.detail.crumb_chapter", {
              name: chapterName(chapter),
            }),
            lines: [line],
            ...(publishing
              ? {
                  action: t("progress.record_command"),
                  disabled: !canRecord,
                }
              : {}),
          },
          opens: { kind: "record", chapter_id: chapter.chapter_id },
          menu: publishing
            ? [
                {
                  id: "confirm",
                  label: t("progress.confirm_command"),
                  disabled:
                    !canRecord ||
                    newest === null ||
                    !canConfirm(view, chapter.chapter_id, newest),
                },
                {
                  id: "revoke",
                  label: t("progress.revoke_command"),
                  disabled: !canRecord || !any,
                },
                ...(mark
                  ? [
                      {
                        id: "revoke_untargeted",
                        label: t("progress.revoke_untargeted_command"),
                        disabled: !canRecord,
                      },
                    ]
                  : []),
              ]
            : [],
        };
      });
  }

  function stockRows(): Row[] {
    const waiting = new Set(
      pending.flatMap((action) =>
        action.kind === "confirm" ? [action.readiness.progress_id] : [],
      ),
    );
    const found = view.chapters.flatMap((chapter): Row[] => {
      const ready = view.readiness.find(
        (item) => item.chapter_id === chapter.chapter_id,
      );
      if (!ready || !matches(chapter, ready.target_id)) return [];
      const number = versionNo(chapter, ready.revision_id) ?? "";
      const target = targetName(ready.target_id);
      return [
        {
          key: ready.progress_id,
          chapter,
          ready,
          untargeted: null,
          name: chapterName(chapter),
          sub: t("progress.version", { number }),
          place: t("progress.place", {
            volume: volumeName(view.volumes, chapter.volume_id),
            where: target,
          }),
          label: t("progress.stock.confirmed"),
          tone: "accent",
          pending: waiting.has(ready.progress_id),
          failed: failedLabel(chapter.chapter_id),
          action: t("progress.stock.open"),
          detail: {
            crumb: t("progress.detail.crumb_stock", {
              name: chapterName(chapter),
              number,
            }),
            lines: [
              t("progress.detail.ready", {
                target,
                language: languageName(view.language_tag),
              }),
              ...(data.connected &&
              !view.targets.some(
                (t) => t.target_id === ready.target_id && t.is_default,
              )
                ? [
                    t("progress.default_only", {
                      name: view.targets.find((t) => t.is_default)?.name ?? "",
                    }),
                  ]
                : []),
            ],
            ...(publishing
              ? {
                  action: t("progress.record_command"),
                  disabled:
                    !canRecord ||
                    (data.connected === true &&
                      !view.targets.some(
                        (t) => t.is_default && t.target_id === ready.target_id,
                      )),
                }
              : {}),
          },
          opens: {
            kind: "record",
            chapter_id: chapter.chapter_id,
            target_id: ready.target_id,
          },
          menu: [],
        },
      ];
    });
    // Chương mới trước, bản cập nhật của Chương đã đăng sau; mỗi nhóm giữ thứ tự kể.
    const updates = found.filter((row) => isUpdate(view, row.ready!));
    const fresh = found.filter((row) => !updates.includes(row));
    const named = (list: Row[], key: string): Row[] =>
      list.map((row) => ({ ...row, group: t(key, { count: list.length }) }));
    return [
      ...named(fresh, "progress.stock.group_new"),
      ...named(updates, "progress.stock.group_update"),
    ];
  }

  function recordRows(): Row[] {
    const waiting = new Set(
      pending.flatMap((action) =>
        action.kind === "record"
          ? [action.record.publication_id]
          : action.kind === "record_many"
            ? action.records.map((item) => item.publication_id)
            : action.kind === "bind" || action.kind === "update"
              ? [action.publication_id]
              : [],
      ),
    );
    return newestFirst(view.records).flatMap((record): Row[] => {
      const chapter = recordChapter(view, record);
      if (!chapter || !matches(chapter, record.target_id)) return [];
      return [recordRow(record, chapter, waiting.has(record.publication_id))];
    });
  }

  function recordRow(
    record: PublicationRecord,
    chapter: ProgressChapter,
    waiting: boolean,
  ): Row {
    const removed = record.record_kind === "unpublish";
    // Bản của ngôn ngữ khác có thể không nằm trong các bản đã lưu của Chương.
    const number = versionNo(chapter, recordRevision(view, record));
    const unbound = !removed && record.revision_id === null;
    // Lần ghi theo lượt chưa gửi xong thì chưa có ID của lõi để sửa.
    const batched = pending.some(
      (action) =>
        action.kind === "record_many" && action.records.includes(record),
    );
    // Hộp sửa cần Chương trong mạch, nên Chương ở Lưu trữ chỉ đọc được.
    const archived = !view.chapters.includes(chapter);
    const editable =
      canRecord &&
      !batched &&
      !archived &&
      record.language_tag === data.language_tag;
    const target = targetName(record.target_id);
    const label = recordLabel(record, isUpdateRecord(view, record));
    const lines = [
      t("progress.detail.record", {
        target,
        day: formatDay(record.published_utc_ms),
      }),
      ...(number
        ? [
            t(removed ? "progress.detail.removed" : "progress.detail.reopen", {
              number,
            }),
          ]
        : []),
    ];
    return {
      key: record.publication_id,
      chapter,
      ready: null,
      untargeted: null,
      name: chapterName(chapter),
      sub: unbound
        ? t("progress.sub.unbound_day", {
            day: formatDay(record.published_utc_ms),
          })
        : number
          ? t("progress.version", { number })
          : "",
      place: t("progress.place", {
        volume: target,
        where: archived
          ? t("progress.archived")
          : languageName(record.language_tag),
      }),
      label,
      tone: unbound ? "warm" : removed ? "muted" : "accent",
      pending: waiting,
      failed: failedLabel(record.chapter_id),
      action: unbound
        ? t("progress.bind_command")
        : removed
          ? t("progress.open_removed")
          : number
            ? t("progress.open_version", { number })
            : t("progress.open_record"),
      actionDisabled:
        unbound &&
        (!editable ||
          !publishing ||
          !chapter.revisions.some((r) => r.pickable !== false)),
      detail: unbound
        ? null
        : {
            crumb: t("progress.detail.crumb_record", {
              name: chapterName(chapter),
              label,
            }),
            lines,
            ...(record.published_link ? { link: record.published_link } : {}),
          },
      opens: { kind: "bind", record },
      menu:
        publishing && !removed
          ? [
              {
                id: "edit",
                label: t("progress.edit_command"),
                disabled: !editable,
              },
              {
                id: "void",
                label: t("progress.void_command"),
                // Lần gỡ hay lần đăng lại còn trỏ tới thì lõi không cho bỏ.
                disabled:
                  !editable ||
                  view.records.some(
                    (item) =>
                      item.replaces_publication_id === record.publication_id,
                  ),
              },
            ]
          : [],
    };
  }

  function filterBy(change: Partial<ProgressFilter>): void {
    filter = { ...filter, ...change };
    showPage(1);
  }

  // Lựa chọn Nhãn đang ẩn ở hai danh sách kia thì giữ lại.
  function clearFilter(): void {
    filterBy(
      tab === "chapters" ? NO_FILTER : { ...NO_FILTER, stage: filter.stage },
    );
    void keepFocus();
  }

  // Nút vừa bấm có thể đã rời trang: focus về tiêu đề, hoặc về «Ghi lần đăng…» khi vừa có nơi đăng.
  export async function keepFocus(prefer?: "record"): Promise<void> {
    await tick();
    const doc = heading?.ownerDocument;
    if (!doc || (doc.activeElement && doc.activeElement !== doc.body)) return;
    if (prefer) recordSlot?.querySelector("button")?.focus();
    if (doc.activeElement === doc.body) heading?.focus();
  }

  function showPage(next: number): void {
    page = next;
    openKey = null;
  }

  function command(row: Row, id: string): void {
    const { chapter_id } = row.chapter;
    if ((id === "edit" || id === "void") && row.opens.kind === "bind") {
      dialog = { kind: id, record: row.opens.record };
      return;
    }
    if (id === "confirm") {
      dialog = { kind: "confirm", chapter_id };
      return;
    }
    const kind = id === "revoke" ? "revoke" : "revoke_untargeted";
    const mark = kind === "revoke" ? row.ready : row.untargeted;
    if (mark) write({ kind, chapter_id, progress_id: mark.progress_id });
  }

  function messageOf(action: ProgressAction): string {
    const chapter = view.chapters.find(
      (item) => item.chapter_id === chaptersOfAction(action)[0],
    );
    const name = chapter ? chapterName(chapter) : "";
    const number =
      chapter && action.kind === "bind"
        ? (versionNo(chapter, action.revision_id) ?? "")
        : "";
    return t(`progress.toast.${action.kind}`, { name, number });
  }

  // Hiện ngay, gửi khi thông báo đóng. Thông báo sau thay thông báo trước nên việc trước tự gửi đi, đúng thứ tự.
  function write(action: ProgressAction): void {
    // Giữ hàm gửi lúc ghi: thông báo có thể đóng sau khi màn đã gỡ.
    const fallback = onsend;
    const send = capture?.(action) ?? (() => fallback!(action));
    const drop = () => {
      pending = pending.filter((item) => item !== action);
    };
    let undone = false;
    const closing = openKey;
    pending = [...pending, action];
    openKey = null;
    // Vẽ và trả focus trước khi hiện thông báo, vì thông báo nhớ nơi đang giữ focus để Hoàn tác trả về đó. Làm
    // trong cùng một lượt để rời trang không thể xen vào trước khi có thông báo.
    flushSync();
    const opener = restoreFocus(closing);
    toast = showToast({
      message: messageOf(action),
      onundo: () => {
        undone = true;
        drop();
        // Đã sang danh sách khác thì nơi mở không còn.
        if (!opener?.isConnected) heading?.focus();
      },
      onclose: () => {
        if (!undone) void send().finally(drop);
      },
    });
  }

  // Lượt vừa ghi, giữ tới khi Hoàn tác, đóng thông báo hoặc rời trang.
  type Batch = Extract<ProgressAction, { kind: "record_many" }>;
  let batch = $state.raw<Batch | null>(null);
  let batchNote = $state("");

  // Lượt được gửi ngay, không chờ thông báo đóng: Hoàn tác là bỏ cả lượt ở lõi.
  function sendNow(action: ProgressAction): Promise<void> {
    const fallback = onsend;
    const send = capture?.(action) ?? (() => fallback!(action));
    flush();
    pending = [...pending, action];
    // Việc của thông báo vừa đóng vào hàng gửi ở vi tác vụ kế, và phải đứng trước.
    return Promise.resolve()
      .then(send)
      .finally(() => {
        pending = pending.filter((item) => item !== action);
      });
  }

  function writeMany(action: Batch): void {
    batch = action;
    batchNote = "";
    void sendNow(action).finally(() => {
      // Lõi không nhận lượt này thì không còn gì để hoàn tác.
      if (
        batch === action &&
        changedSince(view.records, action.records).length ===
          action.records.length
      )
        batch = null;
    });
  }

  function undoMany(): void {
    if (!batch) return;
    const { batch_id, records } = batch;
    const changed = changedSince(view.records, records);
    if (changed.length > 0) {
      const names = changed.flatMap(({ chapter_id }) => {
        const chapter = view.chapters.find(
          (item) => item.chapter_id === chapter_id,
        );
        return chapter ? [chapterName(chapter)] : [];
      });
      batchNote = t("progress.many.changed", { names: names.join(", ") });
      return;
    }
    closeBatch();
    void sendNow({ kind: "void_many", batch_id, records });
  }

  function closeBatch(): void {
    batch = null;
    heading?.focus();
  }

  // Phần chi tiết vừa đóng có thể mang focus theo: về nút của chính hàng đó, hàng đã rời danh sách thì về tiêu đề.
  // Trả về nơi đang giữ focus.
  function restoreFocus(key: string | null): Element | null {
    const doc = heading?.ownerDocument;
    if (!doc) return null;
    if (doc.activeElement === doc.body && key !== null)
      rowNodes[key]?.focusAction();
    if (doc.activeElement === doc.body) heading?.focus();
    return doc.activeElement;
  }

  export function flush(): void {
    if (toast) dismissToast(toast);
  }

  function onclosed(action: ProgressAction | null): void {
    dialog = null;
    many = false;
    if (action?.kind === "record_many") writeMany(action);
    else if (action) write(action);
  }

  onDestroy(flush);
</script>

<svelte:window onpagehide={flush} />

{#snippet list()}
  {#if view.chapters.length === 0}
    <EmptyState
      title={t("progress.first.title")}
      description={t("progress.first.text")}
    >
      {#snippet actions()}
        <Button label={t("progress.first.action")} onclick={onstory} />
      {/snippet}
    </EmptyState>
  {:else}
    <div class="tools">
      <Dropdown
        label={t("progress.filter.volume")}
        options={volumeOptions}
        value={filter.volume}
        onchange={(volume: string) => filterBy({ volume })}
      />
      {#if tab === "chapters"}
        <Dropdown
          label={t("progress.filter.stage")}
          options={stageOptions}
          value={filter.stage}
          onchange={(stage: string) => filterBy({ stage })}
        />
      {/if}
      {#if publishing && view.targets.length > 1}
        {#if usesDropdown(targetOptions.length)}
          <Dropdown
            label={t("progress.filter.target")}
            options={targetOptions}
            value={filter.target}
            onchange={(target: string) => filterBy({ target })}
          />
        {:else}
          <SegmentedControl
            label={t("progress.filter.target")}
            options={targetOptions}
            value={filter.target}
            onchange={(target: string) => filterBy({ target })}
          />
        {/if}
      {/if}
      <p class="counts">
        {#each LEVELS as level (level)}
          {#if counts[level] > 0}
            <span>
              {level === "published" && counts.archived > 0
                ? t("progress.count.published_archived", {
                    count: counts.published,
                    archived: counts.archived,
                  })
                : t(`progress.count.${level}`, { count: counts[level] })}
            </span>
          {/if}
        {/each}
      </p>
    </div>
    {#if rows.length > 0}
      <div class="head" aria-hidden="true">
        <span>{t("progress.column.chapter")}</span>
        <span>
          {t(
            tab === "records"
              ? "progress.column.target"
              : "progress.column.place",
          )}
        </span>
        <span>{t(`progress.column.${tab}`)}</span>
      </div>
      {#each groups as group (group.name)}
        {#if group.name}<h3>{group.name}</h3>{/if}
        <ul aria-label={group.name ?? t(`progress.tab.${tab}`)}>
          {#each group.rows as row (row.key)}
            <ProgressRow
              bind:this={rowNodes[row.key]}
              {row}
              open={openKey === row.key}
              ontoggle={() => (openKey = openKey === row.key ? null : row.key)}
              onaction={() => (dialog = row.opens)}
              oncommand={(id: string) => command(row, id)}
              onfailed={onretry}
            />
          {/each}
        </ul>
      {/each}
      <Pagination
        label={t("progress.pages")}
        summary={t("progress.count.page", {
          count: rows.length,
          size: PAGE_SIZE,
        })}
        page={current}
        {pages}
        onchange={showPage}
      />
    {:else if hasAny}
      <EmptyState
        title={t("progress.no_match.title")}
        description={t("progress.no_match.text")}
      >
        {#snippet actions()}
          <Button label={t("progress.no_match.action")} onclick={clearFilter} />
        {/snippet}
      </EmptyState>
    {:else}
      <EmptyState title={t(`progress.empty.${tab}`)} />
    {/if}
  {/if}
{/snippet}

<div class="page" class:embedded>
  <header>
    {#if embedded}
      <h2 class="hidden" bind:this={heading} tabindex="-1">
        {t("progress.title")}
      </h2>
    {:else}
      <div>
        <p class="crumb">
          {t("progress.crumb", { story: data.story_title })}
        </p>
        <h1 bind:this={heading} tabindex="-1">{t("progress.title")}</h1>
      </div>
    {/if}
    <div class="commands">
      {#if !embedded}
        <Button
          label={t("progress.to_story", { story: data.story_title })}
          onclick={onstory}
        />
      {/if}
      {#if publishing && (!onadd || data.targets.length)}
        {#if ontargets}
          <Button
            label={t("progress.targets.command")}
            disabled={readOnly || blocked}
            onclick={ontargets}
          />
        {/if}
        {#if data.connected}
          <Button
            label={t("progress.many.command")}
            disabled={!canRecord}
            onclick={() => (many = true)}
          />
        {/if}
        <span bind:this={recordSlot}>
          <Button
            label={t("progress.record_command")}
            variant="primary"
            disabled={!canRecord}
            onclick={() => (dialog = { kind: "record" })}
          />
        </span>
      {/if}
    </div>
  </header>
  <Tabs
    label={t("progress.views")}
    tabs={TABS.map((id) => ({ id, label: t(`progress.tab.${id}`) }))}
    selected={tab}
    onselect={(id: string) => {
      tab = id as ProgressTab;
      showPage(1);
    }}
  >
    {#snippet panel()}
      <ViewStateNotice state={situation} {onretry} onreopen={onretry} />
      {#if warning}<div class="notice-slot">{@render warning()}</div>{/if}
      {#if batch}
        <div class="off" role="status">
          <span>
            {t("progress.many.done", {
              count: batch.records.length,
              target: targetName(batch.records[0]?.target_id ?? ""),
            })}
            {batchNote}
          </span>
          <Button
            label={t("progress.many.undo")}
            disabled={!canRecord}
            onclick={undoMany}
          />
          <Button label={t("progress.many.close")} onclick={closeBatch} />
        </div>
      {/if}
      {#if publishing && onadd && !data.targets.length}
        <div class="off empty-target" role="status">
          <span>{t("progress.no_target")}</span>
          <Button
            label={t("progress.add_target")}
            disabled={readOnly || blocked}
            onclick={onadd}
          />
        </div>
      {/if}
      {#if situation === "off"}
        <div class="off" role="status">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M4 6h10M4 12h16M4 18h7M17 4v4M11 10v4M14 16v4" />
          </svg>
          <span>{t("progress.off")}</span>
        </div>
      {/if}
      {#if situation === "loading"}
        <div aria-busy="true"><LoadingState /></div>
      {:else if listed}
        {@render list()}
      {/if}
    {/snippet}
  </Tabs>
</div>

{#if dialog}
  <RecordDialog mode={dialog} data={view} {onclosed} />
{/if}
{#if many}
  <RecordManyDialog data={view} {onclosed} />
{/if}

<style>
  /* Lề do `FeatureFrame` đặt. Cột `.tr4.p`: 1,4 phần, 1 phần, nhãn 232 px, nút 192 px (đủ chỗ cho ⋯). */
  .page {
    container-type: inline-size;
    --progress-columns: minmax(0, 1.4fr) minmax(0, 1fr)
      calc(var(--space-8) * 3 + var(--space-4)) calc(var(--space-7) * 4);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--space-3);
    margin-block-end: var(--space-2);
  }

  /* Nằm trong trang Truyện: các lệnh đứng cùng hàng với ba danh sách, sát mép phải, nên có hay chưa có nơi đăng
     thì danh sách vẫn ở một chỗ. Hẹp quá thì lệnh về hàng riêng phía trên. */
  .embedded {
    position: relative;
  }

  .embedded > header {
    margin-block-end: 0;
  }

  @container (min-width: 46rem) {
    .embedded > header .commands {
      position: absolute;
      inset-block-start: 0;
      inset-inline-end: 0;
      z-index: 1;
    }
  }

  /* Câu báo lỗi còn thấy khi danh sách đã cuộn. */
  .notice-slot {
    position: sticky;
    inset-block-start: 0;
    z-index: 1;
  }

  h3 {
    margin: var(--space-3) 0 var(--space-1);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  p {
    margin: 0;
  }

  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .crumb,
  .counts,
  .head {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Tiêu đề 28 px của bản sao, xấp xỉ gấp đôi cỡ tiêu đề mục. */
  h1 {
    margin: 0;
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-heading) * 2);
    font-weight: var(--font-weight-regular);
    line-height: 1.2;
  }

  h1:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .commands,
  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .counts {
    display: flex;
    flex-wrap: wrap;
    margin-inline-start: auto;
  }

  .counts span + span::before {
    content: "·";
    margin-inline: var(--space-1);
  }

  .off {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-block-end: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .empty-target {
    padding: calc(var(--space-2) + var(--space-1) / 2)
      calc(var(--space-3) + var(--space-1) / 2);
    background: var(--color-paper);
  }
  .empty-target span {
    flex: 1;
  }
  .off svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .page :global(.notice) {
    margin-block-end: var(--space-3);
  }

  .head {
    display: grid;
    grid-template-columns: var(--progress-columns);
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--control-height);
    margin-block-start: var(--space-3);
    padding-inline: var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
    font-weight: var(--font-weight-strong);
  }

  ul {
    margin: 0 0 var(--space-2);
    padding: 0;
    list-style: none;
  }
</style>
