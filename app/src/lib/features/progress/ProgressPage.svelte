<!-- Trang Tiến độ của Truyện (phiếu P-B73, P-F57; A26 mục 1): Theo Chương, Kho sẵn sàng, Lần đăng, mỗi danh sách ở
     khung «Danh sách và trang đọc»; nút và ⋯ chỉ ở trang đọc. Màn chỉ nhận dữ liệu và hàm gửi qua props. Việc ghi hiện ngay với dấu «Đang ghi» và chỉ gửi khi thông báo có Hoàn tác đóng lại, vì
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
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Tabs from "../../ui/basic/Tabs.svelte";
  import { foldVi } from "../../text/fold-vi";
  import type { ListGroup } from "../../ui/list-reader/layout";
  import ListReader from "../../ui/list-reader/ListReader.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import {
    chapterName,
    languageName,
    recordedLabel,
    recordLabel,
    shortDay,
    volumeName,
  } from "./labels";
  import {
    ALL,
    canConfirm,
    applyAction,
    chapterMatches,
    changedSince,
    chaptersOfAction,
    chapterLabels,
    chapterStatus,
    EDITED,
    editedAfterPublished,
    formatDay,
    isUpdate,
    isUpdateRecord,
    levelCounts,
    LEVELS,
    newestFirst,
    NO_FILTER,
    NO_VOLUME,
    readyTarget,
    recordChapter,
    recordRevision,
    savedText,
    STAGES,
    untargetedMark,
    versionNo,
    type ProgressAction,
    type ProgressChapter,
    type ProgressData,
    type ProgressFilter,
    type ProgressGrouping,
    type ProgressTab,
    type PublicationRecord,
    type Readiness,
    type SavedText,
    type UntargetedMark,
  } from "./progress";
  import RecordDialog from "./RecordDialog.svelte";
  import RecordManyDialog from "./RecordManyDialog.svelte";
  import ProgressRow from "./ProgressRow.svelte";
  import type { RecordDialogMode, RowAction, RowView } from "./rows";
  import { pageMemory } from "./page-memory";

  // Mục kèm hộp mà việc chính của mục mở.
  type Row = RowView & {
    readonly chapter: ProgressChapter;
    readonly opens: RecordDialogMode;
    readonly ready: Readiness | null;
    readonly untargeted: UntargetedMark | null;
    // Bản đã lưu mà mục mở lại được.
    readonly saved: SavedText | null;
    // Lần đăng chưa gắn bản mà mục gắn được.
    readonly unbound?: PublicationRecord;
    // Bản để xác nhận lại ngay; bỏ trống thì phải chọn ở hộp.
    readonly fresh?: string;
  };

  interface Props {
    warning?: Snippet;
    blocked?: boolean;
    // Lần đọc đầu lỗi (phiếu P-F78): `situation` là `loading`, `warning` đứng ở chỗ danh sách.
    unread?: boolean;
    onadd?: () => void;
    // Mở hộp «Nơi đăng»; việc đang chờ Hoàn tác được gửi đi trước.
    ontargets?: () => void;
    data: ProgressData;
    situation: ViewState;
    initialFilter?: ProgressFilter;
    // Gửi một việc ghi; xong khi `data` đã có việc đó.
    // Chụp yêu cầu trước khoảng Hoàn tác. Màn mẫu chỉ cần onsend.
    // `onsettled` chạy một lần khi việc rời hàng gửi: lõi đã ghi, hoặc không nhận. Lỗi còn gửi lại được thì chưa chạy.
    capture?: (
      action: ProgressAction,
      onsettled?: (written: boolean) => void,
    ) => () => Promise<void>;
    onsend?: (action: ProgressAction) => Promise<void>;
    onretry: () => void;
    // Mở một bản đã lưu ở khung chỉ đọc (phiếu P-F46).
    onopensaved: (saved: SavedText) => void;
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
    unread = false,
    onadd,
    ontargets,
    data,
    situation,
    initialFilter = NO_FILTER,
    capture,
    onsend,
    onretry,
    onopensaved,
    onstory,
    embedded = false,
    failure,
    memoryKey,
  }: Props = $props();

  // Các việc của mục, ngoài các mã đã có ở `command`.
  const OPEN_SAVED = "open_saved";
  const RECORD = "record";
  const BIND = "bind";
  const RECONFIRM = "reconfirm";

  const TABS: readonly ProgressTab[] = ["chapters", "stock", "records"];
  const GROUPINGS: readonly ProgressGrouping[] = ["volume", "stage"];
  // `.ls-r`: 38 px.
  const ROW_HEIGHT = 38;

  const kept = untrack(() => memoryKey && pageMemory.get(memoryKey));
  let tab = $state<ProgressTab>(kept ? kept.tab : "chapters");
  let filter = $state.raw(kept ? kept.filter : untrack(() => initialFilter));
  let grouping = $state<ProgressGrouping>(kept ? kept.grouping : "volume");
  $effect(() => {
    if (memoryKey) pageMemory.set(memoryKey, { tab, filter, grouping });
  });
  let dialog = $state.raw<RecordDialogMode | null>(null);
  let many = $state(false);
  let heading = $state<HTMLHeadingElement>();
  let recordSlot = $state<HTMLSpanElement>();
  let frame = $state<HTMLDivElement>();
  // Các việc đã hiện trên màn mà chưa gửi xong, theo thứ tự ghi.
  let pending = $state.raw<readonly ProgressAction[]>([]);
  let toast: ToastRequest | null = null;

  const view = $derived(pending.reduce(applyAction, data));
  const readOnly = $derived(situation === "read_only");
  const publishing = $derived(situation !== "off");
  const loading = $derived(situation === "loading");
  // Chưa có dữ liệu thì bộ lọc chưa có gì để lọc; đọc lỗi thì vẫn đổi được.
  const waiting = $derived(loading && !unread);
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

  const statusSegments = $derived([
    {
      value: ALL,
      label: t("progress.filter.any_status"),
      disabled: waiting,
    },
    { value: EDITED, label: t("progress.filter.edited"), disabled: waiting },
  ]);
  const targetOptions = $derived([
    { value: ALL, label: t("progress.filter.any_target") },
    ...view.targets.map(({ target_id, name }) => ({
      value: target_id,
      label: name,
    })),
  ]);

  // Nhóm nút đoạn mờ theo từng lựa chọn.
  const targetSegments = $derived(
    targetOptions.map((option) => ({ ...option, disabled: waiting })),
  );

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
  const groups = $derived(
    [...new Set(rows.map(({ group }) => group.id))].map(
      (id): ListGroup<Row> => {
        const items = rows.filter(({ group }) => group.id === id);
        return { id, label: items[0]?.group.label ?? "", items };
      },
    ),
  );

  const counts = $derived(levelCounts(view, filter.target));

  const targetName = (id: string): string =>
    view.targets.find((item) => item.target_id === id)?.name ?? "";
  const failedLabel = (chapterId: string): string | undefined =>
    failure?.chapters.includes(chapterId) ? failure.label : undefined;
  const atTarget = (targetId: string): boolean =>
    filter.target === ALL || filter.target === targetId;

  // Số và tên ngắn của Chương ở danh sách; chưa đặt tên thì giữ cả câu có số để nhận ra.
  const nameInList = (chapter: ProgressChapter) => ({
    ...(chapter.chapter_no !== null && { number: String(chapter.chapter_no) }),
    name: chapter.title.trim() === "" ? chapterName(chapter) : chapter.title,
  });
  // Dữ kiện của hàng, kèm dấu của lần ghi chưa xong.
  const withMark = (fact: string, waiting: boolean, failed?: string): string =>
    failed
      ? t("progress.not_saved")
      : waiting
        ? [fact, t("progress.pending")].filter(Boolean).join(" · ")
        : fact;
  const openSaved = (saved: SavedText): RowAction => ({
    id: OPEN_SAVED,
    label: t("progress.open_version", { number: saved.version_no }),
  });
  // Lần đăng chưa gắn bản: «Mở bản» vẫn có mặt, mờ kèm lý do.
  const openUnbound = () => ({
    id: OPEN_SAVED,
    label: t("progress.open_published"),
    disabled: true,
    detail: t("progress.open_unbound"),
  });
  const searchText = ({ row: { number, name } }: Row): string =>
    foldVi(`${number ?? ""} ${name}`);

  function chapterRows(): Row[] {
    const waiting = new Set(pending.flatMap(chaptersOfAction));
    const list = view.chapters
      .filter((chapter) => chapterMatches(view, chapter, filter))
      .map((chapter): Row => {
        const status = chapterStatus(view, chapter, filter.target);
        const { live, ready, untargeted } = status;
        const edited = editedAfterPublished(view, chapter.chapter_id, status);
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
        const saved = live
          ? savedText(chapter, live.revision_id, live.published_utc_ms)
          : savedText(
              chapter,
              untargeted?.stage === "published" ? untargeted.revision_id : null,
            );
        const reopening = saved ? [openSaved(saved)] : [];
        const unbound = live?.revision_id === null ? live : undefined;
        const bindable =
          publishing && unbound && !batched(unbound) ? unbound : undefined;
        // Tình trạng của bản đã đăng cần nói ngay ở hàng, thay cho nhãn.
        const news = next
          ? live && !number
            ? t("progress.sub.unbound_update", { next })
            : t("progress.sub.published_update", { number: number ?? "", next })
          : edited === "yes" && number
            ? t("progress.sub.published_edited", { number })
            : null;
        const sub = news
          ? news
          : live
            ? number
              ? t("progress.sub.published", { number })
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
        const labels = [label, shownMark]
          .flatMap((stage) => (stage ? [t(`progress.stage.${stage}`)] : []))
          .join(" · ");
        const saving = waiting.has(chapter.chapter_id);
        const failed = failedLabel(chapter.chapter_id);
        const shownGroup = label ?? shownMark;
        return {
          id: chapter.chapter_id,
          chapter,
          ready: any ?? null,
          untargeted: mark,
          saved,
          name: chapterName(chapter),
          row: {
            ...nameInList(chapter),
            fact: withMark(news ?? labels, saving, failed),
            dot: {
              kind:
                failed || news
                  ? "active"
                  : shownMark
                    ? "done"
                    : label === "planned"
                      ? "planned"
                      : "none",
              label: news && labels ? labels : sub,
            },
          },
          group:
            grouping === "volume"
              ? {
                  id: chapter.volume_id ?? NO_VOLUME,
                  label: volumeName(view.volumes, chapter.volume_id),
                }
              : {
                  id: `stage:${shownGroup ?? ""}`,
                  label: shownGroup
                    ? t(`progress.stage.${shownGroup}`)
                    : t("progress.no_stage"),
                },
          status: labels,
          pending: saving,
          failed,
          lines: [
            line,
            ...(edited === "yes"
              ? [t("progress.detail.edited")]
              : unbound
                ? [t("progress.detail.unbound_edited")]
                : edited === "unknown"
                  ? [t("progress.detail.unknown_edited")]
                  : []),
          ],
          version: sub,
          place: t("progress.place", {
            volume: volumeName(view.volumes, chapter.volume_id),
            where: languageName(view.language_tag),
          }),
          ...(publishing && {
            action: {
              id: RECORD,
              label: t("progress.record_command"),
              disabled: !canRecord,
            },
          }),
          unbound: bindable,
          others: bindable
            ? [
                {
                  id: BIND,
                  label: t("progress.bind_command"),
                  disabled: !canRecord || newest === null,
                },
              ]
            : [],
          opens: { kind: "record", chapter_id: chapter.chapter_id },
          menu: publishing
            ? [
                ...(unbound ? [openUnbound()] : reopening),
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
            : reopening,
        };
      });
    if (grouping === "volume") return list;
    // Nhóm theo thứ tự các mức; trong nhóm giữ thứ tự kể.
    const order = [...STAGES.map((stage) => `stage:${stage}`), "stage:"];
    return list.toSorted(
      (a, b) => order.indexOf(a.group.id) - order.indexOf(b.group.id),
    );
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
      if (!ready || !atTarget(ready.target_id)) return [];
      const number = versionNo(chapter, ready.revision_id) ?? "";
      const target = targetName(ready.target_id);
      const saving = waiting.has(ready.progress_id);
      const failed = failedLabel(chapter.chapter_id);
      const version = t("progress.version", { number });
      const group = isUpdate(view, ready) ? "update" : "new";
      // Kho thật chỉ ghi được ở nơi đăng mặc định.
      const recordable =
        !data.connected ||
        view.targets.some(
          (item) => item.is_default && item.target_id === ready.target_id,
        );
      const saved = savedText(chapter, ready.revision_id);
      const edited = readyTarget(view, ready)?.edited_after_ready ?? "no";
      const notes = [
        ...(edited === "yes" ? [t("progress.stock.edited")] : []),
        ...(chapter.stage === "writing" ? [t("progress.stock.rewriting")] : []),
      ];
      // Chương có nhiều phiên bản thì không đoán bản nào là bản mới: để tác giả chọn ở hộp.
      const pickable = chapter.revisions.filter((r) => r.pickable !== false);
      const fresh = pickable.length === 1 ? pickable[0] : undefined;
      return [
        {
          // Mỗi Chương có tối đa một mốc, và xác nhận lại thì vẫn là hàng này.
          id: chapter.chapter_id,
          chapter,
          ready,
          untargeted: null,
          saved,
          name: chapterName(chapter),
          row: {
            ...nameInList(chapter),
            fact: withMark(notes.join(" · ") || version, saving, failed),
            dot: {
              kind: failed || notes.length > 0 ? "active" : "done",
              label: notes.length > 0 ? version : t("progress.stock.confirmed"),
            },
          },
          group: { id: group, label: t(`progress.stock.group_${group}`) },
          status: t("progress.stock.confirmed"),
          pending: saving,
          failed,
          lines: [
            t("progress.detail.ready", {
              target,
              language: languageName(view.language_tag),
            }),
            ...notes,
            // Mốc không còn mở được: nói rõ, không mở bản khác thay.
            ...(saved
              ? edited === "unknown"
                ? [t("progress.stock.unknown_edited")]
                : []
              : [t("progress.detail.gone")]),
            ...(recordable
              ? []
              : [
                  t("progress.default_only", {
                    name: view.targets.find((t) => t.is_default)?.name ?? "",
                  }),
                ]),
          ],
          version,
          place: t("progress.place", {
            volume: volumeName(view.volumes, chapter.volume_id),
            where: target,
          }),
          ...(publishing && {
            action: {
              id: RECORD,
              label: t("progress.record_command"),
              disabled: !canRecord || !recordable,
            },
          }),
          fresh: fresh?.revision_id,
          others: [
            ...(saved
              ? [{ id: OPEN_SAVED, label: t("progress.stock.open") }]
              : []),
            ...(publishing && edited === "yes"
              ? [
                  {
                    id: RECONFIRM,
                    label: t(
                      fresh
                        ? "progress.stock.reconfirm"
                        : "progress.stock.reconfirm_choose",
                    ),
                    disabled:
                      !canRecord ||
                      !recordable ||
                      !pickable.some(
                        ({ revision_id }) =>
                          revision_id !== ready.revision_id &&
                          canConfirm(view, chapter.chapter_id, revision_id),
                      ),
                  },
                ]
              : []),
          ],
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
    return found.toSorted(
      (a, b) =>
        Number(a.group.id === "update") - Number(b.group.id === "update"),
    );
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
    const list = newestFirst(view.records).flatMap((record): Row[] => {
      const chapter = recordChapter(view, record);
      if (!chapter || !atTarget(record.target_id)) return [];
      return [recordRow(record, chapter, waiting.has(record.publication_id))];
    });
    // Nơi đăng theo thứ tự ở «Nơi đăng»; trong mỗi nơi, mới trước cũ sau.
    const order = view.targets.map(({ target_id }) => target_id);
    return list.toSorted(
      (a, b) => order.indexOf(a.group.id) - order.indexOf(b.group.id),
    );
  }

  // Lần gỡ mở lại bản của lần bị gỡ, nên mang ngày của lần đó.
  const publishedAt = (record: PublicationRecord): number =>
    record.record_kind === "unpublish"
      ? (view.records.find(
          (item) => item.publication_id === record.replaces_publication_id,
        )?.published_utc_ms ?? record.published_utc_ms)
      : record.published_utc_ms;

  // Lần ghi theo lượt chưa gửi xong thì chưa có ID của lõi để sửa.
  const batched = (record: PublicationRecord): boolean =>
    pending.some(
      (action) =>
        action.kind === "record_many" && action.records.includes(record),
    );

  function recordRow(
    record: PublicationRecord,
    chapter: ProgressChapter,
    waiting: boolean,
  ): Row {
    const removed = record.record_kind === "unpublish";
    // Bản của ngôn ngữ khác có thể không nằm trong các bản đã lưu của Chương.
    const revision = recordRevision(view, record);
    const number = versionNo(chapter, revision);
    const saved =
      record.language_tag === data.language_tag
        ? savedText(chapter, revision, publishedAt(record))
        : null;
    const unbound = !removed && record.revision_id === null;
    // Hộp sửa cần Chương trong mạch, nên Chương ở Lưu trữ chỉ đọc được.
    const archived = !view.chapters.includes(chapter);
    const editable =
      canRecord &&
      !batched(record) &&
      !archived &&
      record.language_tag === data.language_tag;
    const target = targetName(record.target_id);
    // Số lúc đăng khi Chương đã đổi số (P-G88).
    const recorded = recordedLabel(record, chapter.chapter_no);
    const label = recordLabel(record, isUpdateRecord(view, record));
    const failed = failedLabel(record.chapter_id);
    const place = t("progress.place", {
      volume: target,
      where: archived
        ? t("progress.archived")
        : languageName(record.language_tag),
    });
    return {
      id: record.publication_id,
      chapter,
      ready: null,
      untargeted: null,
      saved,
      name: chapterName(chapter),
      row: {
        ...nameInList(chapter),
        fact: withMark(
          archived
            ? t("progress.place", {
                volume: shortDay(record.published_utc_ms),
                where: t("progress.archived"),
              })
            : label,
          waiting,
          failed,
        ),
        dot: {
          kind: failed || unbound ? "active" : removed ? "planned" : "done",
          label: archived ? label : place,
        },
      },
      group: { id: record.target_id, label: target },
      status: label,
      pending: waiting,
      failed,
      lines: [
        unbound
          ? t("progress.detail.unbound", { target })
          : t("progress.detail.record", {
              target,
              day: formatDay(record.published_utc_ms),
            }),
        ...(recorded ? [recorded] : []),
        ...(removed && saved && number
          ? [t("progress.detail.removed", { number })]
          : []),
        // Không mở được thì nói vì sao, không mở bản khác thay.
        ...(saved || unbound || revision === null
          ? []
          : [
              archived
                ? t("progress.detail.archived")
                : record.language_tag === data.language_tag
                  ? t("progress.detail.gone")
                  : t("progress.detail.other_language", {
                      language: languageName(record.language_tag),
                    }),
            ]),
      ],
      version: number
        ? t("progress.version", { number })
        : t("progress.sub.unbound"),
      place,
      ...(record.published_link && { link: record.published_link }),
      ...(saved && { action: openSaved(saved) }),
      ...(unbound && {
        action: {
          id: BIND,
          label: t("progress.bind_command"),
          disabled:
            !editable ||
            !publishing ||
            !chapter.revisions.some((r) => r.pickable !== false),
        },
        unbound: record,
      }),
      others: [],
      opens: { kind: "bind", record },
      menu:
        publishing && !removed
          ? [
              ...(unbound ? [openUnbound()] : []),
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
  }

  // Lựa chọn Tình trạng đang ẩn ở hai danh sách kia thì giữ lại.
  function clearFilter(): void {
    flushSync(() =>
      filterBy(
        tab === "chapters"
          ? NO_FILTER
          : { ...NO_FILTER, status: filter.status },
      ),
    );
    // Nút vừa bấm đã rời trang: về tiêu đề trước khi khung danh sách tự chọn một hàng.
    heading?.focus();
  }

  // Nút vừa bấm có thể đã rời trang: focus về tiêu đề, hoặc về «Ghi lần đăng…» khi vừa có nơi đăng.
  export async function keepFocus(prefer?: "record"): Promise<void> {
    await tick();
    const doc = heading?.ownerDocument;
    if (!doc || (doc.activeElement && doc.activeElement !== doc.body)) return;
    if (prefer) recordSlot?.querySelector("button")?.focus();
    if (doc.activeElement === doc.body) heading?.focus();
  }

  function command(row: Row, id: string): void {
    const { chapter_id } = row.chapter;
    if (id === OPEN_SAVED) {
      if (row.saved) onopensaved(row.saved);
      return;
    }
    if (id === RECORD) {
      dialog = row.opens;
      return;
    }
    if (id === BIND) {
      if (row.unbound) dialog = { kind: "bind", record: row.unbound };
      return;
    }
    if (id === RECONFIRM) {
      if (row.ready && row.fresh)
        write({
          kind: "confirm",
          readiness: {
            progress_id: globalThis.crypto.randomUUID(),
            chapter_id,
            target_id: row.ready.target_id,
            revision_id: row.fresh,
          },
        });
      else dialog = { kind: "confirm", chapter_id };
      return;
    }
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
    pending = [...pending, action];
    // Vẽ và trả focus trước khi hiện thông báo, vì thông báo nhớ nơi đang giữ focus để Hoàn tác trả về đó. Làm
    // trong cùng một lượt để rời trang không thể xen vào trước khi có thông báo.
    flushSync();
    const opener = restoreFocus();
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

  // Lượt vừa ghi, giữ tới khi Hoàn tác, đóng thông báo hoặc rời trang. Lượt lỗi còn nằm trong hàng gửi thì vẫn giữ,
  // để Thử lại ghi xong là Hoàn tác được; dải chỉ hiện khi đang gửi hoặc lõi đã ghi.
  type Batch = Extract<ProgressAction, { kind: "record_many" }>;
  let batch = $state.raw<Batch | null>(null);
  let batchWritten = $state(false);
  let batchNote = $state("");

  // Lượt được gửi ngay, không chờ thông báo đóng: Hoàn tác là bỏ cả lượt ở lõi.
  function sendNow(
    action: ProgressAction,
    onsettled?: (written: boolean) => void,
  ): Promise<void> {
    const fallback = onsend;
    const send =
      capture?.(action, onsettled) ??
      (() => fallback!(action).then(() => onsettled?.(true)));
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
    batchWritten = false;
    batchNote = "";
    void sendNow(action, (written) => {
      if (batch !== action) return;
      batchWritten = written;
      // Lõi không nhận lượt này thì không còn gì để hoàn tác.
      if (!written) batch = null;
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

  // Mục vừa rời danh sách mang theo trang đọc và nút vừa bấm: về mục đang chọn thay nó, hết mục thì về tiêu đề.
  // Trả về nơi đang giữ focus.
  function restoreFocus(): Element | null {
    const doc = heading?.ownerDocument;
    if (!doc) return null;
    if (doc.activeElement === doc.body)
      frame?.querySelector<HTMLElement>("[data-stop]")?.focus();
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

{#snippet tools()}
  <div class="tools">
    {#if tab === "chapters"}
      <SegmentedControl
        label={t("progress.filter.status")}
        options={statusSegments}
        value={filter.status}
        onchange={(status: string) => filterBy({ status })}
      />
    {/if}
    {#if publishing && view.targets.length > 1}
      {#if usesDropdown(targetOptions.length)}
        <Dropdown
          label={t("progress.filter.target")}
          options={targetOptions}
          value={filter.target}
          disabled={waiting}
          onchange={(target: string) => filterBy({ target })}
        />
      {:else}
        <SegmentedControl
          label={t("progress.filter.target")}
          options={targetSegments}
          value={filter.target}
          onchange={(target: string) => filterBy({ target })}
        />
      {/if}
    {/if}
    {#if !loading}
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
    {/if}
  </div>
{/snippet}

{#snippet list()}
  <!-- Mọi Chương đều ở Lưu trữ thì lần đăng của chúng vẫn phải đọc được. -->
  {#if view.chapters.length === 0 && view.records.length === 0}
    <EmptyState
      title={t("progress.first.title")}
      description={t("progress.first.text")}
    >
      {#snippet actions()}
        <Button label={t("progress.first.action")} onclick={onstory} />
      {/snippet}
    </EmptyState>
  {:else}
    {@render tools()}
    <div bind:this={frame}>
      {#key tab}
        <ListReader
          view={`progress:${memoryKey ?? ""}:${tab}`}
          label={t(`progress.tab.${tab}`)}
          {groups}
          row={(item: Row) => item.row}
          rowHeight={ROW_HEIGHT}
          filter={(item: Row, query: string) =>
            searchText(item).includes(foldVi(query))}
          onprimary={(item: Row) => {
            if (item.action && !item.action.disabled)
              command(item, item.action.id);
          }}
          title={({ name }: Row) => name}
        >
          {#snippet tools()}
            {#if tab === "chapters"}
              <SegmentedControl
                label={t("progress.grouping")}
                options={GROUPINGS.map((value) => ({
                  value,
                  label: t(`progress.grouping.${value}`),
                }))}
                value={grouping}
                onchange={(value: ProgressGrouping) => (grouping = value)}
              />
            {/if}
          {/snippet}
          {#snippet empty()}
            {#if hasAny}
              <EmptyState
                title={t("progress.no_match.title")}
                description={t("progress.no_match.text")}
              >
                {#snippet actions()}
                  <Button
                    label={t("progress.no_match.action")}
                    onclick={clearFilter}
                  />
                {/snippet}
              </EmptyState>
            {:else}
              <EmptyState
                title={t(
                  tab === "chapters"
                    ? "progress.first.title"
                    : `progress.empty.${tab}`,
                )}
              />
            {/if}
          {/snippet}
          {#snippet readerHead(item: Row)}
            <span class="status">
              {withMark(item.status, item.pending)}
              {#if item.failed}
                <span class="failed">{t("progress.not_saved")}</span>
              {/if}
            </span>
            <div class="actions">
              {#if item.failed}
                <Button label={item.failed} onclick={onretry} />
              {/if}
              {#if item.action}
                {@const { id, label, disabled } = item.action}
                <Button
                  {label}
                  variant="primary"
                  {disabled}
                  onclick={() => command(item, id)}
                />
              {/if}
              {#each item.others as { id, label, disabled } (id)}
                <Button {label} {disabled} onclick={() => command(item, id)} />
              {/each}
              {#if item.menu.length > 0}
                <MenuButton
                  items={item.menu}
                  label={t("progress.more", { name: item.name })}
                  onselect={(id: string) => command(item, id)}
                >
                  <svg class="dots" viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M6 12h.01M12 12h.01M18 12h.01" />
                  </svg>
                </MenuButton>
              {/if}
            </div>
          {/snippet}
          {#snippet reader(item: Row)}
            <ProgressRow row={item} />
          {/snippet}
        </ListReader>
      {/key}
    </div>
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
          {#if loading}&nbsp;{:else}
            {t("progress.crumb", { story: data.story_title })}{/if}
        </p>
        <h1 bind:this={heading} tabindex="-1">{t("progress.title")}</h1>
      </div>
    {/if}
    <div class="commands">
      {#if !embedded}
        <Button
          label={t("progress.to_story", { story: data.story_title })}
          disabled={loading}
          onclick={onstory}
        />
      {/if}
      {#if publishing && (!onadd || loading || data.targets.length)}
        {#if ontargets}
          <Button
            label={t("progress.targets.command")}
            disabled={loading || readOnly || blocked}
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
    }}
  >
    {#snippet panel()}
      <ViewStateNotice state={situation} {onretry} onreopen={onretry} />
      {#if warning && !unread}
        <div class="notice-slot">{@render warning()}</div>
      {/if}
      {#if batch && (batchWritten || pending.includes(batch))}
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
      {#if publishing && !loading && onadd && !data.targets.length}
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
      {#if loading}
        {@render tools()}
        <div class="unread" aria-busy={unread ? undefined : "true"}>
          {#if unread}{@render warning?.()}{:else}<LoadingState />{/if}
        </div>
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
  /* Chỗ danh sách khi chưa đọc được, cách hàng bộ lọc như các khối khác. */
  .unread {
    margin-block-start: var(--space-3);
  }

  /* Lề do `FeatureFrame` đặt. */
  .page {
    container-type: inline-size;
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
  .counts {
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

  .tools {
    margin-block-end: var(--space-3);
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

  /* `.ls-ph > span`: chữ phụ chiếm phần còn lại, đẩy nút sang phải. */
  /* Đầu trang đọc hẹp thì các nút xuống dòng, chữ tình trạng vẫn đọc được. */
  .status {
    flex: 1;
    min-inline-size: calc(var(--space-8) * 2);
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }

  .failed {
    color: var(--color-error);
  }

  .dots {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 3;
    stroke-linecap: round;
  }
</style>
