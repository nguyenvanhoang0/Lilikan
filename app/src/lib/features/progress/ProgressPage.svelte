<!-- Trang Tiến độ của Truyện (phiếu P-B73; A26 mục 1): Theo Chương, Kho sẵn sàng, Lần đăng. Màn chỉ nhận dữ liệu
     và hàm gửi qua props. Việc ghi hiện ngay với dấu «Đang ghi» và chỉ gửi khi thông báo có Hoàn tác đóng lại, vì
     lõi chỉ ghi thêm lần đăng. -->
<script lang="ts">
  import { type Snippet, flushSync, onDestroy, untrack } from "svelte";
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
  import {
    chapterName,
    languageName,
    recordedLabel,
    recordLabel,
  } from "./labels";
  import {
    ALL,
    canConfirm,
    applyAction,
    chapterMatches,
    chapterOfAction,
    chapterStatus,
    formatDay,
    newestFirst,
    NO_FILTER,
    NO_VOLUME,
    PAGE_SIZE,
    recordRevision,
    savedText,
    shownStage,
    stageCounts,
    untargetedMark,
    versionNo,
    type ProgressAction,
    type ProgressChapter,
    type ProgressData,
    type ProgressFilter,
    type ProgressTab,
    type PublicationRecord,
    type Readiness,
    type SavedText,
    type UntargetedMark,
  } from "./progress";
  import ProgressRow from "./ProgressRow.svelte";
  import RecordDialog from "./RecordDialog.svelte";
  import type { RecordDialogMode, RowView } from "./rows";

  // Hàng kèm hộp mà nút việc của hàng mở.
  type Row = RowView & {
    readonly chapter: ProgressChapter;
    readonly opens: RecordDialogMode;
    readonly ready: Readiness | null;
    readonly untargeted: UntargetedMark | null;
    // Bản đã lưu mà hàng mở lại được.
    readonly saved: SavedText | null;
  };

  interface Props {
    warning?: Snippet;
    blocked?: boolean;
    // Lần đọc đầu lỗi (phiếu P-F78): `situation` là `loading`, `warning` đứng ở chỗ danh sách.
    unread?: boolean;
    onadd?: () => void;
    data: ProgressData;
    situation: ViewState;
    initialFilter?: ProgressFilter;
    // Gửi một việc ghi; xong khi `data` đã có việc đó.
    // Chụp yêu cầu trước khoảng Hoàn tác. Màn mẫu chỉ cần onsend.
    capture?: (action: ProgressAction) => () => Promise<void>;
    onsend?: (action: ProgressAction) => Promise<void>;
    onretry: () => void;
    // Mở một bản đã lưu ở khung chỉ đọc (phiếu P-F46).
    onopensaved: (saved: SavedText) => void;
    // Về trang Truyện.
    onstory: () => void;
    // Nằm trong hàng tab của trang Truyện: tên Truyện và lối về đã ở trên (phiếu P-F18).
    embedded?: boolean;
  }

  let {
    warning,
    blocked = false,
    unread = false,
    onadd,
    data,
    situation,
    initialFilter = NO_FILTER,
    capture,
    onsend,
    onretry,
    onopensaved,
    onstory,
    embedded = false,
  }: Props = $props();

  // Mục ⋯ của hàng, ngoài các mã đã có ở `command`.
  const OPEN_SAVED = "open_saved";
  const RECORD = "record";
  const DETAIL = "detail";

  const TABS: readonly ProgressTab[] = ["chapters", "stock", "records"];

  let tab = $state<ProgressTab>("chapters");
  let filter = $state.raw(untrack(() => initialFilter));
  let page = $state(1);
  let openKey = $state<string | null>(null);
  let dialog = $state.raw<RecordDialogMode | null>(null);
  let heading = $state<HTMLHeadingElement>();
  // Các hàng đang vẽ, theo khóa.
  const rowNodes = $state<
    Record<
      string,
      { focusAction: () => void; showDetail: () => Promise<void> } | null
    >
  >({});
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

  const volumeOptions = $derived([
    { value: ALL, label: t("progress.filter.any_volume") },
    ...view.volumes.map(({ volume_id, title }) => ({
      value: volume_id,
      label: title,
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
  const pages = $derived(Math.max(1, Math.ceil(rows.length / PAGE_SIZE)));
  const current = $derived(Math.min(page, pages));
  const shown = $derived(
    rows.slice((current - 1) * PAGE_SIZE, current * PAGE_SIZE),
  );

  const targetName = (id: string): string =>
    view.targets.find((item) => item.target_id === id)?.name ?? "";
  const volumeName = (chapter: ProgressChapter): string =>
    view.volumes.find((item) => item.volume_id === chapter.volume_id)?.title ??
    t("progress.no_volume");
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
    const waiting = new Set(pending.map(chapterOfAction));
    return view.chapters
      .filter((chapter) => matches(chapter))
      .map((chapter): Row => {
        const { stage, live, ready, untargeted } = chapterStatus(
          view,
          chapter,
          filter.target,
        );
        const label = shownStage(stage, view.enabled_stages);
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
        const saved = live
          ? savedText(chapter, live.revision_id, live.published_utc_ms)
          : savedText(
              chapter,
              untargeted?.stage === "published" ? untargeted.revision_id : null,
            );
        const reopening = saved
          ? [
              {
                id: OPEN_SAVED,
                label: t("progress.open_version", { number: saved.version_no }),
              },
            ]
          : [];
        const sub = live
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
        return {
          key: chapter.chapter_id,
          chapter,
          ready: any ?? null,
          untargeted: mark,
          saved,
          name: chapterName(chapter),
          sub,
          place: t("progress.place", {
            volume: volumeName(chapter),
            where: languageName(view.language_tag),
          }),
          label: label
            ? t(`progress.stage.${label}`)
            : data.connected
              ? t("progress.no_stage")
              : null,
          tone: label === "published" || label === "ready" ? "accent" : "plain",
          pending: waiting.has(chapter.chapter_id),
          action: t("progress.open"),
          detail: {
            crumb: t("progress.detail.crumb_chapter", {
              name: chapterName(chapter),
            }),
            lines: [line],
            ...(publishing
              ? {
                  action: t("progress.record_command"),
                  disabled: !canRecord || newest === null,
                }
              : {}),
          },
          opens: { kind: "record", chapter_id: chapter.chapter_id },
          menu: publishing
            ? [
                ...reopening,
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
  }

  function stockRows(): Row[] {
    const waiting = new Set(
      pending.flatMap((action) =>
        action.kind === "confirm" ? [action.readiness.progress_id] : [],
      ),
    );
    return view.chapters.flatMap((chapter): Row[] => {
      const ready = view.readiness.find(
        (item) => item.chapter_id === chapter.chapter_id,
      );
      if (!ready || !matches(chapter, ready.target_id)) return [];
      const number = versionNo(chapter, ready.revision_id) ?? "";
      const target = targetName(ready.target_id);
      const saved = savedText(chapter, ready.revision_id);
      // Kho thật chỉ ghi được ở nơi đăng mặc định.
      const byDefault =
        !data.connected ||
        view.targets.some(
          (t) => t.is_default && t.target_id === ready.target_id,
        );
      return [
        {
          key: ready.progress_id,
          chapter,
          ready,
          untargeted: null,
          saved,
          name: chapterName(chapter),
          sub: t("progress.version", { number }),
          place: t("progress.place", {
            volume: volumeName(chapter),
            where: target,
          }),
          label: t("progress.stock.confirmed"),
          tone: "accent",
          pending: waiting.has(ready.progress_id),
          action: t("progress.stock.open"),
          // Mốc không còn mở được: nói rõ, không mở hộp hay bản khác thay.
          detail: saved
            ? null
            : {
                crumb: t("progress.detail.crumb_record", {
                  name: chapterName(chapter),
                  label: t("progress.stock.confirmed"),
                }),
                lines: [t("progress.detail.gone")],
              },
          opens: {
            kind: "record",
            chapter_id: chapter.chapter_id,
            target_id: ready.target_id,
            revision_id: ready.revision_id,
          },
          menu: publishing
            ? [
                {
                  id: RECORD,
                  label: t("progress.record_command"),
                  disabled: !canRecord || !byDefault,
                  ...(!byDefault && {
                    detail: t("progress.default_only", {
                      name: view.targets.find((t) => t.is_default)?.name ?? "",
                    }),
                  }),
                },
              ]
            : [],
        },
      ];
    });
  }

  function recordRows(): Row[] {
    const waiting = new Set(
      pending.flatMap((action) =>
        action.kind === "record"
          ? [action.record.publication_id]
          : action.kind === "bind"
            ? [action.publication_id]
            : [],
      ),
    );
    return newestFirst(view.records).flatMap((record): Row[] => {
      const { archived_chapter: archived, chapter_id } = record;
      const chapter =
        view.chapters.find((item) => item.chapter_id === chapter_id) ??
        (archived && {
          ...archived,
          chapter_id,
          volume_id: null,
          stage: null,
          revisions: [],
        });
      if (!chapter || !matches(chapter, record.target_id)) return [];
      return [recordRow(record, chapter, waiting.has(record.publication_id))];
    });
  }

  // Lần gỡ mở lại bản của lần bị gỡ, nên mang ngày của lần đó.
  const publishedAt = (record: PublicationRecord): number =>
    record.record_kind === "unpublish"
      ? (view.records.find(
          (item) => item.publication_id === record.replaces_publication_id,
        )?.published_utc_ms ?? record.published_utc_ms)
      : record.published_utc_ms;

  function recordRow(
    record: PublicationRecord,
    chapter: ProgressChapter,
    waiting: boolean,
  ): Row {
    const removed = record.record_kind === "unpublish";
    // Bản của ngôn ngữ khác có thể không nằm trong các bản đã lưu của Chương.
    const revision = recordRevision(view, record);
    const number =
      versionNo(chapter, revision) ??
      record.archived_chapter?.version_no ??
      null;
    const saved =
      record.language_tag === data.language_tag
        ? savedText(chapter, revision, publishedAt(record))
        : null;
    const unbound =
      !removed && record.revision_id === null && !record.archived_chapter;
    const target = targetName(record.target_id);
    const recorded = recordedLabel(record, chapter.chapter_no);
    // Nút của hàng chạy thẳng việc khác, nên phần chi tiết mở từ ⋯. Lần chưa gắn bản chỉ có chi tiết khi có số để nói.
    const direct = (saved !== null && !removed) || unbound;
    const lines = [
      t("progress.detail.record", {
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
            record.archived_chapter
              ? t("progress.detail.archived")
              : record.language_tag === data.language_tag
                ? t("progress.detail.gone")
                : t("progress.detail.other_language", {
                    language: languageName(record.language_tag),
                  }),
          ]),
      ...(record.published_link
        ? [t("progress.detail.link", { link: record.published_link })]
        : []),
    ];
    return {
      key: record.publication_id,
      chapter,
      ready: null,
      untargeted: null,
      saved,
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
        where: languageName(record.language_tag),
      }),
      label: recordLabel(record),
      tone: unbound ? "warm" : removed ? "muted" : "accent",
      pending: waiting,
      action: unbound
        ? t("progress.bind_command")
        : removed
          ? t("progress.open_removed")
          : saved
            ? t("progress.open_version", { number: saved.version_no })
            : t("progress.open_record"),
      actionDisabled:
        unbound &&
        (!canRecord ||
          !publishing ||
          record.language_tag !== data.language_tag ||
          !chapter.revisions.some((r) => r.pickable !== false)),
      detail:
        unbound && !recorded
          ? null
          : {
              direct,
              ...(removed &&
                saved && {
                  action: t("progress.open_version", {
                    number: saved.version_no,
                  }),
                }),
              crumb: t("progress.detail.crumb_record", {
                name: chapterName(chapter),
                label: recordLabel(record),
              }),
              lines,
            },
      opens: { kind: "bind", record },
      menu:
        direct && (!unbound || recorded)
          ? [{ id: DETAIL, label: t("progress.open_record") }]
          : [],
    };
  }

  function filterBy(change: Partial<ProgressFilter>): void {
    filter = { ...filter, ...change };
    showPage(1);
  }

  export function focusHeading(): void {
    heading?.focus();
  }

  // Lựa chọn Nhãn đang ẩn ở hai danh sách kia thì giữ lại.
  function clearFilter(): void {
    filterBy(
      tab === "chapters" ? NO_FILTER : { ...NO_FILTER, stage: filter.stage },
    );
  }

  function showPage(next: number): void {
    page = next;
    openKey = null;
  }

  // Nút việc của hàng: mở bản đã lưu, hoặc hộp của hàng. Hàng Theo Chương có cả hai thì bản đã lưu nằm ở ⋯.
  function act(row: Row): void {
    if (row.saved && tab !== "chapters") onopensaved(row.saved);
    else dialog = row.opens;
  }

  function command(row: Row, id: string): void {
    const { chapter_id } = row.chapter;
    if (id === OPEN_SAVED) {
      if (row.saved) onopensaved(row.saved);
      return;
    }
    if (id === DETAIL) {
      void rowNodes[row.key]?.showDetail();
      return;
    }
    if (id === RECORD) {
      dialog = row.opens;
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
      (item) => item.chapter_id === chapterOfAction(action),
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
    if (action) write(action);
  }

  onDestroy(flush);
</script>

<svelte:window onpagehide={flush} />

{#snippet tools()}
  <div class="tools">
    <Dropdown
      label={t("progress.filter.volume")}
      options={volumeOptions}
      value={filter.volume}
      disabled={waiting}
      onchange={(volume: string) => filterBy({ volume })}
    />
    {#if tab === "chapters"}
      <Dropdown
        label={t("progress.filter.stage")}
        options={stageOptions}
        value={filter.stage}
        disabled={waiting}
        onchange={(stage: string) => filterBy({ stage })}
      />
    {/if}
    {#if publishing}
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
    {#if situation !== "loading"}
      <p class="counts">
        <span>
          {t("progress.count.chapters", { count: view.chapters.length })}
        </span>
        {#each stageCounts(view, filter.target) as item (item.stage)}
          <span>
            {t("progress.count.stage", {
              count: item.count,
              stage: t(`progress.stage.${item.stage}`),
            })}
          </span>
        {/each}
      </p>
    {/if}
  </div>
{/snippet}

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
    {@render tools()}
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
      <ul aria-label={t(`progress.tab.${tab}`)}>
        {#each shown as row (row.key)}
          <ProgressRow
            bind:this={rowNodes[row.key]}
            {row}
            open={openKey === row.key}
            ontoggle={() => (openKey = openKey === row.key ? null : row.key)}
            onaction={() => act(row)}
            oncommand={(id: string) => command(row, id)}
          />
        {/each}
      </ul>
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

<div class="page">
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
        <Button
          label={t("progress.record_command")}
          variant="primary"
          disabled={!canRecord}
          onclick={() => (dialog = { kind: "record" })}
        />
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
      {#if !unread}{@render warning?.()}{/if}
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

<style>
  /* Chỗ danh sách khi chưa đọc được, cách hàng bộ lọc như các khối khác. */
  .unread {
    margin-block-start: var(--space-3);
  }

  /* Lề do `FeatureFrame` đặt. Cột `.tr4.p`: 1,4 phần, 1 phần, nhãn 232 px, nút 192 px (đủ chỗ cho ⋯). */
  .page {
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
