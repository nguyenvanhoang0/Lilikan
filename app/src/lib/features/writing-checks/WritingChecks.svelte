<!-- Mục Kiểm tra của cột công cụ (phiếu P-B98; A0 `.ck`). Chỉ hiện kết quả và gọi hàm truyền vào; nơi dùng đọc bài,
     tính lại và tô chỗ trên trang. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { isAppError } from "../../bridge/gen/commands";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import {
    CHECK_SECTIONS,
    type CheckBook,
    type FailedWrite,
    type CheckSectionId,
    type WriteResult,
  } from "./check-book";
  import { CHECK_KINDS, type CheckKind } from "./check-items";
  import {
    withoutKinds,
    type CheckReport,
    type LengthFinding,
    type RepeatFinding,
  } from "./checks";
  import CheckRow from "./CheckRow.svelte";
  import CheckTotals from "./CheckTotals.svelte";
  import { readDismissalKey, withWords } from "./dismissal-key";
  import {
    formatNumber,
    lengthText,
    paragraphList,
    paragraphSpan,
    repeatText,
    scopeLabel,
    scopesOf,
    unitOf,
    type RowText,
    type WritingPlace,
  } from "./labels";
  import { limitsFor, type CheckLanguage } from "./limits";
  import type { ActiveWalk } from "./live-text";
  import type { CheckRowData, TotalItem } from "./rows";
  import { WalkedPlace } from "./walked-place";
  import type { TextRange } from "./tokens";
  import { PARAMS } from "../../types/gen/params";
  import {
    candidateKey,
    candidateRows,
    entryKey,
    mentionRows,
    type WikiCandidate,
    type WikiEntry,
    type WikiNames,
  } from "./wiki";

  interface Props {
    // Kết quả đủ mọi loại; loại tác giả đã tắt do cột này bỏ. Null khi chưa đọc xong bài.
    report: CheckReport | null;
    language: CheckLanguage | null;
    place: WritingPlace;
    situation: ViewState;
    book: CheckBook;
    // Null khi công cụ Wiki tắt: ẩn mục Từ khóa Wiki.
    wiki: WikiNames | null;
    // Độ dài dự kiến của Chương.
    goal?: number;
    // Số việc của Chương này đang mở ở Cần xử lý.
    reviewCount?: number;
    // Trang chứa cột đã có dải báo tình trạng kho thì cột không vẽ lại.
    showNotice?: boolean;
    // Lỗi đọc điều đã bỏ qua: có thì chỉ hiện phần không cần tới nó (phiếu P-F79).
    unread?: unknown;
    onreread?: () => void;
    // Lỗi đọc tên Wiki, nằm trong mục Từ khóa Wiki.
    wikiError?: unknown;
    onrereadwiki?: () => void;
    // Dòng đang tô trên trang và lượt đi qua các chỗ của nó.
    active?: ActiveWalk;
    // Sang chỗ trước hay chỗ sau của dòng đang tô.
    onstep?: (by: -1 | 1) => void;
    // Esc trong cột: thôi tô.
    onclear?: () => void;
    ongo: (key: string, paragraphNos: readonly number[]) => void;
    onopen: (entry: WikiEntry) => void;
    onlink: (candidate: WikiCandidate, entry: WikiEntry) => void;
    onreview: () => void;
  }

  let {
    report: full,
    language,
    place,
    situation,
    book,
    wiki,
    goal,
    reviewCount = 0,
    showNotice = true,
    unread,
    onreread,
    wikiError,
    onrereadwiki,
    active,
    onstep,
    onclear,
    ongo,
    onopen,
    onlink,
    onreview,
  }: Props = $props();

  // Số dòng hiện trước «Xem thêm»; chưa có trong `tham_so_mac_dinh.toml`.
  const ROW_LIMIT = 5;
  const WIKI_ROW_LIMIT = 6;

  interface PlacedRow extends CheckRowData {
    readonly paragraphNos: readonly number[];
    // Chỗ mà dòng đang nói tới, và số nơi khác của nó; dòng của Từ khóa Wiki không có.
    readonly ranges?: readonly TextRange[];
    readonly others?: number;
  }

  interface Section {
    readonly id: CheckSectionId;
    readonly rows: readonly PlacedRow[];
    readonly totals: readonly TotalItem[];
    readonly note: string;
    // Loại báo đang tắt làm mục này trống; có thì `note` kèm nút bật lại.
    readonly off?: readonly CheckKind[];
    // Từ lặp chia hai nhóm: cụm từ rồi tới từ. Thiếu thì cả mục là một danh sách.
    readonly groups?: readonly RowGroup[];
  }

  interface RowGroup {
    readonly title: string;
    readonly rows: readonly PlacedRow[];
  }

  const id = $props.id();
  let root = $state<HTMLElement>();
  let arranging = $state(false);
  let asking = $state<string>();
  let dismissedOpen = $state(false);

  const unit = $derived(unitOf(language));
  const limits = $derived(language && limitsFor(language));
  const report = $derived(full && withoutKinds(full, book.off));
  const writable = $derived(
    situation !== "read_only" && situation !== "busy" && situation !== "locked",
  );
  const locked = $derived({
    disabled: !writable,
    reason: t("loi.vault.read_only"),
  });
  const available = $derived(
    CHECK_SECTIONS.filter((section) =>
      section === "wiki"
        ? wiki !== null || wikiError !== undefined
        : section === "totals" || limits !== null,
    ),
  );
  const shownIds = $derived(
    book.order.filter(
      (section) =>
        available.includes(section) &&
        (arranging || !book.hidden.includes(section)),
    ),
  );
  const activeKey = $derived(active?.key);
  const walking = $derived(active?.many === true);
  const walkDone = $derived(walking && active?.total === 0);
  // Tách khỏi dòng đang đi, vì dòng đó đổi theo từng phím gõ.
  const built = $derived(
    report ? shownIds.map((section) => sectionOf(section, report)) : [],
  );
  const sections = $derived(built.map(keepActive));

  // Dòng đang đi, như lần cuối bộ tính còn báo. Không phải `$state`: chỉ ghi và đọc khi tính lại `sections`.
  let kept:
    | {
        readonly section: CheckSectionId;
        readonly group: string;
        readonly index: number;
        readonly row: PlacedRow;
      }
    | undefined;
  const walked = new WalkedPlace();

  // Sửa vài chỗ thì bộ tính thôi báo, nhưng dòng đang đi vẫn ở đúng chỗ cũ tới khi đi hết (phiếu P-F79). Bộ tính đã
  // chuyển sang nơi khác của cùng từ cũng vậy; sửa xong nơi này thì dòng mới nói tới nơi kế (phiếu P-G95).
  function keepActive(section: Section): Section {
    const groups = section.groups ?? [{ title: "", rows: section.rows }];
    const change = (run: (row: PlacedRow) => PlacedRow[]): Section => {
      const apply = (rows: readonly PlacedRow[]) =>
        rows.flatMap((row) => (row.key === activeKey ? run(row) : [row]));
      return {
        ...section,
        rows: apply(section.rows),
        groups: section.groups
          ?.map((group) => ({ ...group, rows: apply(group.rows) }))
          .filter((group) => group.rows.length > 0),
      };
    };
    for (const { title, rows } of groups) {
      const index = rows.findIndex(({ key }) => key === activeKey);
      if (index === -1) continue;
      const row = rows[index];
      if (walkDone) {
        const left = walked.left(row);
        return change(() => [{ ...row, left }]);
      }
      if (
        walking &&
        active &&
        kept?.row.key === activeKey &&
        !walked.sees(row, active.ranges)
      )
        return insertKept(change(() => []));
      walked.start(row);
      kept = { section: section.id, group: title, index, row };
      return section;
    }
    return insertKept(section);
  }

  function insertKept(section: Section): Section {
    if (!walking || kept?.row.key !== activeKey || kept?.section !== section.id)
      return section;
    const { group, index, row } = kept;
    const insert = (rows: readonly PlacedRow[]) =>
      rows.toSpliced(index, 0, row);
    const { groups: named, ...rest } = section;
    const whole = { ...rest, note: "", off: undefined };
    // Nhóm của dòng đã trống nên không còn trong danh sách nhóm.
    if (!named) return { ...whole, rows: insert(section.rows) };
    const own = named.some(({ title }) => title === group)
      ? named
      : [...named, { title: group, rows: [] }];
    return {
      ...whole,
      rows: [...section.rows, row],
      groups: own.map((item) =>
        item.title === group ? { ...item, rows: insert(item.rows) } : item,
      ),
    };
  }

  const rowsOf = (section: Section): readonly PlacedRow[] =>
    (section.groups ?? [section]).flatMap(({ rows }) =>
      shownRows(
        rows,
        section.id === "wiki" ? WIKI_ROW_LIMIT : ROW_LIMIT,
        book.expanded.includes(section.id),
      ),
    );
  // Các dòng đang hiện: lượt ghi hỏng nằm ngay dưới dòng của nó, dòng không còn thì lên đầu cột (phiếu P-F79).
  const visibleKeys = $derived(
    new Set([
      ...sections
        .filter(({ id }) => !book.hidden.includes(id))
        .flatMap((section) => rowsOf(section).map(({ key }) => key)),
      ...(dismissedOpen ? book.listed.map((row) => row.id) : []),
    ]),
  );

  // Dòng đang đi luôn thấy, kể cả khi thứ tự mới đẩy nó xuống dưới «Xem thêm».
  const shownRows = (
    rows: readonly PlacedRow[],
    limit: number,
    expanded: boolean,
  ): readonly PlacedRow[] =>
    expanded
      ? rows
      : rows.filter(({ key }, index) => index < limit || key === activeKey);

  // «Đã sửa hết» ở lại đủ để đọc, như một thông báo ngắn, rồi dòng mới rời.
  $effect(() => {
    if (!walkDone) return;
    const timer = globalThis.setTimeout(
      () => onclear?.(),
      PARAMS.cua_so.thong_bao_tu_an,
    );
    return () => globalThis.clearTimeout(timer);
  });

  // Đọc lại xong thì khối báo lỗi rời cây cùng nút Thử lại.
  let reread: (() => unknown) | undefined;
  function readAgain(
    error: () => unknown,
    run: (() => void) | undefined,
  ): void {
    reread = error;
    run?.();
  }
  $effect(() => {
    void [unread, wikiError, report];
    if (!report || !reread || reread() !== undefined) return;
    reread = undefined;
    const page = root?.ownerDocument;
    // Tác giả đã sang chỗ khác trong lúc chờ thì thôi.
    if (page?.activeElement === page?.body)
      root?.querySelector<HTMLElement>("[data-arrange]")?.focus();
  });

  // Chỉ báo xong sau khi kho đã nhận. Lượt hỏng hiện ở đầu cột; cột không còn mở thì báo bằng thông báo ngắn.
  async function announce(
    result: Promise<WriteResult>,
    done: string,
    failed: string,
  ): Promise<void> {
    const outcome = await result;
    if (outcome.ok) showToast({ message: done });
    else if (!outcome.shown)
      showToast({ message: `${failed} ${errorText(outcome.error)}` });
  }

  const errorText = (error: unknown): string =>
    t(`loi.${isAppError(error) ? error.code : "internal.bug"}`);
  const failedText = (kind: "add" | "remove", title: string): string =>
    t(`writing_checks.failed.${kind}`, { title });
  const doneText = (title: string, scope: string): string =>
    t("writing_checks.toast.dismissed", {
      title,
      scope: scope.toLocaleLowerCase("vi"),
    });

  function dismiss(
    text: RowText,
    detail: string,
    row: Omit<Parameters<CheckBook["dismiss"]>[0], "title" | "detail">,
    done = doneText(text.title, scopeLabel(row.scope, place)),
  ): void {
    const scope = scopeLabel(row.scope, place);
    asking = undefined;
    // Kho giới hạn độ dài chữ hiện lại.
    const clip = (value: string) =>
      [...value].slice(0, PARAMS.kiem_tra.bo_qua_chu_toi_da).join("");
    void announce(
      book.dismiss({
        ...row,
        title: clip(text.title),
        detail: clip(t("writing_checks.dismissed.detail", { scope, detail })),
      }),
      done,
      failedText("add", text.title),
    );
  }

  function restore(id: string, title: string): void {
    void announce(
      book.restore(id),
      t("writing_checks.toast.restored", { title }),
      failedText("remove", title),
    );
  }

  async function retry({ id: write, kind, title }: FailedWrite): Promise<void> {
    void announce(
      book.retry(write),
      t(
        kind === "add"
          ? "writing_checks.toast.dismissed_again"
          : "writing_checks.toast.restored",
        { title },
      ),
      failedText(kind, title),
    );
    // Nút Thử lại vừa rời cây.
    await tick();
    const page = root?.ownerDocument;
    if (page?.activeElement === page?.body)
      root?.querySelector<HTMLElement>("[data-arrange]")?.focus();
  }

  function repeatRow(finding: RepeatFinding): PlacedRow {
    const text = repeatText(finding, unit, place);
    const paragraphs = paragraphList(finding.paragraphNos);
    const detail = t("writing_checks.dismissed.paragraphs", { paragraphs });
    // Còn nơi khác thì dòng chuyển sang nơi đó, nên phải nói vừa bỏ qua ở đâu.
    const left = finding.leftIfDismissed;
    const doneHere =
      left > 0
        ? t("writing_checks.toast.dismissed_here", {
            title: text.title,
            paragraphs,
            count: left,
          })
        : undefined;
    return {
      ...text,
      key: finding.key,
      places: finding.places.join(" · "),
      hint: t("writing_checks.repeat.go"),
      paragraphNos: finding.paragraphNos,
      ranges: finding.ranges,
      others: finding.others,
      actions: [
        {
          label: t("writing_checks.dismiss"),
          name: t("writing_checks.dismiss.name", {
            title: text.title,
          }),
          ...locked,
          run: () => undefined,
        },
      ],
      question: t("writing_checks.dismiss.ask", { text: finding.text }),
      scopes: scopesOf(place).map((scope) => ({
        label: scopeLabel(scope, place),
        name: scopeLabel(scope, place),
        run: () =>
          dismiss(
            text,
            detail,
            {
              key: finding.key,
              scope,
              ...(scope === "here" && {
                paragraphIds: [
                  ...new Set(
                    finding.ranges.map(({ paragraphId }) => paragraphId),
                  ),
                ],
              }),
            },
            scope === "here" ? doneHere : undefined,
          ),
      })),
    };
  }

  function lengthRow(finding: LengthFinding): PlacedRow {
    const text = lengthText(finding, unit, limits?.paragraphOver ?? 0);
    const paragraph = finding.paragraphNo;
    return {
      ...text,
      key: finding.key,
      paragraphNos: [paragraph],
      ranges: finding.ranges,
      others: finding.others,
      actions: [
        {
          label: t("writing_checks.dismiss"),
          name: t("writing_checks.dismiss.name_at", {
            title: text.title,
            paragraph,
          }),
          ...locked,
          run: () =>
            dismiss(
              text,
              t("writing_checks.dismissed.paragraphs", {
                paragraphs: paragraph,
              }),
              {
                // Nhớ số tiếng lúc này, để dài thêm nhiều thì báo lại.
                key:
                  finding.kind === "same_start"
                    ? finding.key
                    : withWords(finding.key, finding.count),
                scope: "here",
              },
            ),
        },
      ],
    };
  }

  function wikiRows(current: CheckReport, names: WikiNames): PlacedRow[] {
    const dismissed = book.dismissed.map(({ key }) => key);
    const pending = candidateRows(current, names).filter(
      ({ candidate }) =>
        unread === undefined && !dismissed.includes(candidateKey(candidate.id)),
    );
    return [
      ...pending.map(({ candidate, entry, match }): PlacedRow => {
        const params = { text: candidate.text, name: entry.name };
        const key = candidateKey(candidate.id);
        const title = t("writing_checks.wiki.pending_title", params);
        return {
          key,
          title: t("writing_checks.wiki.pending", params),
          detail: t("writing_checks.wiki.pending_detail", {
            kind: entry.kind,
            paragraphs: match.paragraphNos[0],
          }),
          dot: "pending",
          paragraphNos: match.paragraphNos.slice(0, 1),
          actions: [
            {
              label: t("writing_checks.wiki.link"),
              name: t("writing_checks.wiki.link_name", params),
              ...locked,
              run: () => {
                // Dòng này sắp thành tên đã nhận, không phải đang sửa dở.
                onclear?.();
                onlink(candidate, entry);
              },
            },
            {
              label: t("writing_checks.dismiss"),
              name: t("writing_checks.dismiss.name", {
                title: `“${candidate.text}”`,
              }),
              ...locked,
              run: () =>
                dismiss(
                  { title, detail: "" },
                  t("writing_checks.dismissed.wiki"),
                  { key, scope: "doc" },
                ),
            },
          ],
        };
      }),
      ...mentionRows(current, names).map(({ entry, match }): PlacedRow => ({
        key: entryKey(entry.id),
        title: t("writing_checks.wiki.mention", {
          name: entry.name,
          count: match.ranges.length,
        }),
        detail: t("writing_checks.wiki.mention_detail", {
          kind: entry.kind,
          paragraphs: paragraphSpan(match.paragraphNos),
        }),
        dot: "entry",
        paragraphNos: match.paragraphNos,
        actions: [
          {
            label: t("writing_checks.wiki.open"),
            name: t("writing_checks.wiki.open_name", { name: entry.name }),
            run: () => onopen(entry),
          },
        ],
      })),
    ];
  }

  function countTotals({ totals }: CheckReport): TotalItem[] {
    return [
      {
        label: t(
          language === "vi"
            ? "writing_checks.totals.vi"
            : "writing_checks.totals.word",
        ),
        value: formatNumber(totals.words),
      },
      {
        label: t("writing_checks.totals.characters"),
        value: formatNumber(totals.characters),
      },
      {
        label: t("writing_checks.totals.sentences"),
        value: t("writing_checks.totals.sentences_value", {
          count: formatNumber(totals.sentences),
        }),
        unit: t("writing_checks.totals.estimate"),
      },
      {
        label: t("writing_checks.totals.paragraphs"),
        value: formatNumber(totals.paragraphs),
      },
    ];
  }

  function lengthTotals({ totals }: CheckReport): TotalItem[] {
    const item = (name: string, value: number): TotalItem => ({
      label: t(`writing_checks.totals.${name}`),
      value: formatNumber(value),
      unit,
    });
    return [
      item("average_sentence", totals.averageSentence),
      item("longest_sentence", totals.longestSentence),
      item("average_paragraph", totals.averageParagraph),
      item("longest_paragraph", totals.longestParagraph),
    ];
  }

  function sectionOf(section: CheckSectionId, current: CheckReport): Section {
    const base: Section = { id: section, rows: [], totals: [], note: "" };
    if (current.totals.words === 0)
      return {
        ...base,
        note: t(
          section === "totals"
            ? "writing_checks.empty"
            : "writing_checks.empty.other",
        ),
      };
    if (section === "totals")
      return { ...base, totals: countTotals(current), note: goalNote() };
    if (section === "wiki") {
      const rows = wiki ? wikiRows(current, wiki) : [];
      return {
        ...base,
        rows,
        note:
          rows.length === 0 && wikiError === undefined
            ? t("writing_checks.wiki.none")
            : "",
      };
    }
    if (unread !== undefined)
      return {
        ...base,
        totals: section === "length" ? lengthTotals(current) : [],
        note: t("writing_checks.unread.section"),
      };
    if (section === "repeat") {
      const [phrases, words] = [true, false].map((phrase) =>
        current.repeats
          .filter((finding) => finding.phrase === phrase)
          .map(repeatRow),
      );
      const rows = [...phrases, ...words];
      return {
        ...base,
        rows,
        // Chỉ có từ thì tên mục đã nói đúng điều đó.
        ...(phrases.length > 0 && {
          groups: [
            { title: t("writing_checks.kind.phrase_repeat"), rows: phrases },
            { title: t("writing_checks.kind.word_repeat"), rows: words },
          ].filter((group) => group.rows.length > 0),
        }),
        ...(rows.length === 0 &&
          limits &&
          emptyNote(
            ["word_repeat", "phrase_repeat"],
            "writing_checks.repeat.off",
            current.muted.repeats,
            t("writing_checks.repeat.none", {
              count: limits.repeatCount,
              window: limits.repeatWindow,
              unit,
            }),
          )),
      };
    }
    const rows = current.lengths.map(lengthRow);
    return {
      ...base,
      rows,
      totals: lengthTotals(current),
      ...(rows.length === 0 &&
        limits &&
        emptyNote(
          ["long", "same_start"],
          "writing_checks.length.off",
          current.muted.lengths,
          t("writing_checks.length.none", {
            sentence: limits.sentenceOver,
            paragraph: limits.paragraphOver,
            unit,
          }),
        )),
    };
  }

  // Mục trống vì tác giả đã tắt hay đã bỏ qua thì nói đúng như vậy, không nói là bài không có. Loại đầu của `kinds`
  // là loại mà câu «không có» nói tới.
  function emptyNote(
    kinds: readonly CheckKind[],
    offKey: string,
    // Số lượt bỏ qua đang che một chỗ của bài này; lượt của Chương khác trong Truyện không kể (phiếu P-G95).
    muted: number,
    none: string,
  ): Pick<Section, "note" | "off"> {
    if (book.off.includes(kinds[0]))
      return {
        note: t(offKey),
        off: kinds.filter((kind) => book.off.includes(kind)),
      };
    return {
      note:
        muted > 0
          ? t("writing_checks.none_but_dismissed", { count: muted })
          : none,
    };
  }

  // Nút «Bật lại» rời cây sau khi bấm.
  async function turnOn(
    section: CheckSectionId,
    kinds: readonly CheckKind[],
  ): Promise<void> {
    for (const kind of kinds) book.setOff(kind, false);
    await tick();
    (
      root?.querySelector<HTMLElement>(
        `[data-check-section="${section}"] [data-go]`,
      ) ?? root?.querySelector<HTMLElement>("[data-arrange]")
    )?.focus();
  }

  // Câu cuối cột chỉ nói các ngưỡng đang dùng.
  const limitsNote = $derived.by(() => {
    if (!limits || !language) return t("writing_checks.limits.none");
    const parts = [
      ...(book.off.includes("word_repeat") ? [] : ["repeat"]),
      ...(book.off.includes("long") ? [] : ["long"]),
    ];
    if (parts.length === 0) return "";
    return t(
      parts.length === 2
        ? "writing_checks.limits"
        : `writing_checks.limits.only_${parts[0]}`,
      {
        repeat: limits.repeatCount,
        window: limits.repeatWindow,
        sentence: limits.sentenceOver,
        paragraph: limits.paragraphOver,
        unit,
        language: t(`writing_checks.limits.${language}`),
      },
    );
  });

  const goalPercent = $derived(
    report && goal ? Math.round((report.totals.words / goal) * 100) : 0,
  );

  const goalNote = (): string =>
    goal
      ? t("writing_checks.totals.goal", {
          goal: formatNumber(goal),
          unit,
          percent: goalPercent,
        })
      : "";

  // Hàng đổi chỗ làm nút vừa bấm rời cây rồi vào lại, nên phải đặt lại focus.
  async function move(
    event: MouseEvent,
    section: CheckSectionId,
    step: -1 | 1,
  ): Promise<void> {
    const button = event.currentTarget;
    book.move(section, step, shownIds);
    await tick();
    if (button instanceof HTMLElement) button.focus();
  }

  // Dòng đang giữ focus có thể đổi chỗ hoặc mất khi tính lại, bỏ qua, gắn hay báo lại: đưa focus về đúng dòng đó,
  // không còn thì về dòng thế chỗ.
  let held: { key: string; index: number } | undefined;
  let restored: string | undefined;

  const goButtons = () => [
    ...(root?.querySelectorAll<HTMLElement>("[data-go]") ?? []),
  ];
  const keyOf = (element: Element | null | undefined) =>
    element?.closest<HTMLElement>("[data-check-row]")?.dataset.checkRow;

  $effect.pre(() => {
    void [report, book.dismissed, wiki, activeKey];
    const active = root?.ownerDocument.activeElement;
    const key = root?.contains(active ?? null) ? keyOf(active) : undefined;
    held =
      key === undefined
        ? undefined
        : { key, index: goButtons().findIndex((item) => keyOf(item) === key) };
  });

  $effect(() => {
    void [report, book.dismissed, wiki, activeKey];
    const page = root?.ownerDocument;
    const wanted = restored;
    restored = undefined;
    if (!held || page?.activeElement !== page?.body) return;
    const buttons = goButtons();
    const key = wanted ?? held.key;
    const target =
      buttons.find((item) => keyOf(item) === key) ??
      buttons[Math.min(Math.max(held.index, 0), buttons.length - 1)] ??
      root?.querySelector<HTMLElement>("[data-arrange]");
    target?.focus();
  });
</script>

{#snippet failed(failure: FailedWrite)}
  <div data-check-failure>
    <ErrorState
      error={failure.error}
      message={`${failedText(failure.kind, failure.title)} ${errorText(failure.error)}`}
      onretry={() => void retry(failure)}
    />
  </div>
{/snippet}

{#snippet failuresOf(key: string)}
  {#each book.failures.filter(({ rowKey }) => rowKey === key) as failure (failure.id)}
    {@render failed(failure)}
  {/each}
{/snippet}

<!-- Các nút trong cột nhận phím; Esc chỉ được giữ lại khi đang có chỗ tô. -->
<div
  class="checks"
  role="presentation"
  bind:this={root}
  onkeydown={(event) => {
    if (active === undefined || event.key !== "Escape" || event.isComposing)
      return;
    event.preventDefault();
    event.stopPropagation();
    onclear?.();
  }}
  data-writing-checks
>
  {#if showNotice}<ViewStateNotice state={situation} />{/if}
  {#each book.failures.filter(({ rowKey }) => !visibleKeys.has(rowKey)) as failure (failure.id)}
    {@render failed(failure)}
  {/each}
  {#if situation === "loading" || !report}
    <LoadingState />
  {:else}
    <div>
      <button
        type="button"
        class="chip"
        aria-pressed={arranging}
        data-arrange
        onclick={() => (arranging = !arranging)}
      >
        {t("writing_checks.arrange")}
      </button>
    </div>
    {#if arranging && limits}
      <fieldset data-check-kinds>
        <legend>{t("writing_checks.kinds")}</legend>
        {#each CHECK_KINDS as kind (kind)}
          <Checkbox
            label={t(`writing_checks.kind.${kind}`)}
            checked={!book.off.includes(kind)}
            onchange={(checked: boolean) => {
              // Tắt loại nào thì dòng đang đi của loại đó cũng rời.
              if (!checked) onclear?.();
              book.setOff(kind, !checked);
            }}
          />
        {/each}
      </fieldset>
    {/if}
    <div class="sections">
      {#each sections as section, index (section.id)}
        {@const title = t(`writing_checks.section.${section.id}`)}
        {@const hidden = book.hidden.includes(section.id)}
        {@const limit = section.id === "wiki" ? WIKI_ROW_LIMIT : ROW_LIMIT}
        {@const expanded = book.expanded.includes(section.id)}
        {@const groups = section.groups ?? [{ title: "", rows: section.rows }]}
        {@const rest = groups.reduce(
          (sum, group) =>
            sum +
            group.rows.length -
            shownRows(group.rows, limit, false).length,
          0,
        )}
        <section
          aria-labelledby={`${id}-${section.id}`}
          data-check-section={section.id}
        >
          <h3 id={`${id}-${section.id}`}>
            <span>{title}</span>
            {#if section.rows.length > 0}
              <span
                class="count"
                class:info={section.id === "wiki"}
                title={t(
                  section.id === "wiki"
                    ? "writing_checks.count.info"
                    : "writing_checks.count.warn",
                  { count: section.rows.length },
                )}
                data-section-count
              >
                {section.rows.length}
              </span>
            {/if}
          </h3>
          {#if arranging}
            <div class="arrange">
              <button
                type="button"
                class="step"
                aria-label={t("writing_checks.arrange.up", { section: title })}
                aria-disabled={index === 0}
                onclick={(event) => void move(event, section.id, -1)}
              >
                ↑
              </button>
              <button
                type="button"
                class="step"
                aria-label={t("writing_checks.arrange.down", {
                  section: title,
                })}
                aria-disabled={index === sections.length - 1}
                onclick={(event) => void move(event, section.id, 1)}
              >
                ↓
              </button>
              <Checkbox
                label={t("writing_checks.arrange.show_section", {
                  section: title,
                })}
                checked={!hidden}
                onchange={(checked: boolean) =>
                  book.setHidden(section.id, !checked)}
              />
            </div>
          {/if}
          {#if !hidden}
            {#if section.totals.length > 0}
              <CheckTotals items={section.totals} />
            {/if}
            {#if section.id === "totals" && goalPercent > 0}
              <div class="bar" aria-hidden="true">
                <i style:inline-size={`${Math.min(goalPercent, 100)}%`}></i>
              </div>
            {/if}
            {#if section.id === "wiki" && wikiError !== undefined}
              <ErrorState
                error={wikiError}
                message={`${t("writing_checks.failed.wiki")} ${errorText(wikiError)}`}
                onretry={() => readAgain(() => wikiError, onrereadwiki)}
              />
            {/if}
            {#if section.note}
              <p>
                {section.note}
                {#if section.off}
                  <button
                    type="button"
                    class="again"
                    onclick={() => void turnOn(section.id, section.off ?? [])}
                  >
                    {t("writing_checks.turn_on")}
                  </button>
                {/if}
              </p>
            {/if}
            {#each groups as group, order (group.title)}
              {#if group.rows.length > 0}
                {#if group.title}
                  <h4 id={`${id}-${section.id}-${order}`}>{group.title}</h4>
                {/if}
                <ul
                  aria-labelledby={group.title
                    ? `${id}-${section.id}-${order}`
                    : undefined}
                >
                  {#each shownRows(group.rows, limit, expanded) as row (row.key)}
                    <CheckRow
                      {row}
                      asking={asking === row.key}
                      active={active?.key === row.key ? active : undefined}
                      {onstep}
                      ongo={() => ongo(row.key, row.paragraphNos)}
                      onask={(open: boolean) =>
                        (asking = open ? row.key : undefined)}
                    >
                      {#snippet failure()}{@render failuresOf(
                          row.key,
                        )}{/snippet}
                    </CheckRow>
                  {/each}
                </ul>
              {/if}
            {/each}
            {#if rest > 0}
              <button
                type="button"
                class="more"
                aria-expanded={expanded}
                onclick={() => book.setExpanded(section.id, !expanded)}
              >
                {expanded
                  ? t("writing_checks.less")
                  : t("writing_checks.more", {
                      count: rest,
                    })}
              </button>
            {/if}
          {/if}
        </section>
      {/each}
    </div>
    {#if unread !== undefined}
      <section data-check-dismissed>
        <h3>{t("writing_checks.unread.title")}</h3>
        <ErrorState
          error={unread}
          message={`${t("writing_checks.failed.dismissed")} ${errorText(unread)}`}
          onretry={() => readAgain(() => unread, onreread)}
        />
      </section>
    {:else if book.listed.length > 0}
      <section data-check-dismissed>
        <h3>
          <button
            type="button"
            class="toggle"
            aria-expanded={dismissedOpen}
            onclick={() => (dismissedOpen = !dismissedOpen)}
          >
            <span class="caret" aria-hidden="true">▾</span>
            {t("writing_checks.dismissed.title", {
              count: book.listed.length,
            })}
          </button>
        </h3>
        {#if dismissedOpen}
          <ul>
            {#each book.listed as row (row.id)}
              <CheckRow
                row={{
                  key: row.id,
                  title: row.title,
                  detail: row.detail,
                  actions: [
                    {
                      label: t("writing_checks.dismissed.restore"),
                      name: t("writing_checks.dismissed.restore_name", {
                        title: row.title,
                      }),
                      ...locked,
                      run: () => {
                        restored = readDismissalKey(row.key).row;
                        restore(row.id, row.title);
                      },
                    },
                  ],
                }}
              >
                {#snippet failure()}{@render failuresOf(row.id)}{/snippet}
              </CheckRow>
            {/each}
          </ul>
        {/if}
      </section>
    {/if}
    {#if place === "chapter" && reviewCount > 0}
      <button type="button" class="review" onclick={onreview}>
        <span>{t("writing_checks.review", { count: reviewCount })}</span>
        <span aria-hidden="true">›</span>
      </button>
    {/if}
    {#if limitsNote}<p data-check-limits>{limitsNote}</p>{/if}
  {/if}
</div>

<style>
  .checks {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text);
  }

  .sections {
    display: grid;
    gap: var(--space-4);
  }

  section {
    min-inline-size: 0;
  }

  /* Khung rộng chia hai cột như A0. */
  @container (min-width: 460px) {
    .sections {
      display: block;
      columns: 2;
      column-gap: var(--space-5);
    }

    .sections section {
      break-inside: avoid;
      margin-block-end: var(--space-4);
    }
  }

  fieldset {
    display: grid;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    padding: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  h3 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--space-5);
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    line-height: var(--line-height-label);
    text-transform: uppercase;
  }

  .count {
    flex: none;
    box-sizing: border-box;
    min-inline-size: calc(var(--space-4) + var(--space-1));
    padding: var(--border-width) var(--space-1);
    border: var(--border-width) solid var(--color-warm);
    border-radius: var(--radius-pill);
    color: var(--color-warm);
    letter-spacing: 0;
    text-align: center;
  }

  .count.info {
    border-color: var(--color-line);
    color: var(--color-text-muted);
  }

  p {
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
  }

  .checks > p {
    margin: 0;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  button:hover {
    background: var(--color-selected);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .chip {
    min-block-size: calc(var(--space-5) + var(--space-1));
    padding-inline: var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-pill);
    background: var(--color-paper);
  }

  .chip[aria-pressed="true"] {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  .arrange {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    margin-block-end: var(--space-1);
  }

  .step {
    inline-size: var(--control-height);
    block-size: var(--control-height);
    border: var(--border-width) solid var(--color-control-line);
    background: var(--color-paper);
  }

  .step[aria-disabled="true"] {
    color: var(--color-text-muted);
    opacity: 0.5;
    cursor: default;
  }

  .bar {
    block-size: var(--space-1);
    margin-block-start: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-line);
    overflow: hidden;
  }

  .bar i {
    display: block;
    block-size: 100%;
    background: var(--color-accent);
  }

  /* Chế độ tương phản của Windows bỏ màu nền tự đặt. */
  @media (forced-colors: active) {
    .bar {
      border: var(--border-width) solid CanvasText;
    }

    .bar i {
      forced-color-adjust: none;
      background: Highlight;
    }
  }

  h4 {
    margin: var(--space-2) 0 0;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  .again {
    min-block-size: calc(var(--space-5) + var(--space-1));
    padding-inline: var(--space-1);
    color: var(--color-accent);
  }

  .more {
    min-block-size: calc(var(--space-5) + var(--space-1));
    padding-inline: var(--space-2);
    color: var(--color-accent);
    font-size: var(--font-size-label);
  }

  .toggle {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    inline-size: 100%;
    min-block-size: calc(var(--space-5) + var(--space-1));
    padding: var(--space-1);
    letter-spacing: inherit;
    text-align: start;
    text-transform: inherit;
  }

  .toggle[aria-expanded="false"] .caret {
    transform: rotate(-90deg);
  }

  .review {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-block-size: calc(var(--space-6) + var(--space-1));
    padding: var(--space-1) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    text-align: start;
  }

  /* Trang viết nằm ngoài cột nên lớp tô phải là lớp chung. */
  :global(.ProseMirror .check-hit) {
    border-radius: var(--border-width);
    background: var(--color-find);
  }

  :global(.ProseMirror .check-here) {
    background: var(--color-find-current);
    color: var(--color-on-find-current);
  }

  /* Chế độ tương phản của Windows bỏ màu nền tự đặt. */
  @media (forced-colors: active) {
    :global(.ProseMirror .check-hit) {
      forced-color-adjust: none;
      background: Mark;
      color: MarkText;
    }

    :global(.ProseMirror .check-here) {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }
  }
</style>
