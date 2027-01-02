<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { newOpId } from "../../bridge/commands";
  import type {
    DraftResults,
    SampleIndexStatus,
    ScopeOption,
    SearchCommands,
    SearchHint,
    SearchOpenTarget,
    WikiType,
  } from "../../bridge/search";
  import { t } from "../../i18n/translate";
  import type { StoryId } from "../../types/gen/StoryId";
  import { PARAMS } from "../../types/gen/params";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import Pagination from "../../ui/basic/Pagination.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import ConditionChip from "./ConditionChip.svelte";
  import QueryLine from "./QueryLine.svelte";
  import SearchDensity from "./SearchDensity.svelte";
  import SearchElsewhere from "./SearchElsewhere.svelte";
  import SearchPreview from "./SearchPreview.svelte";
  import SearchResults from "./SearchResults.svelte";
  import { withStoryScopes } from "../../bridge/search";
  import { choiceOf, pickScope, storyOf } from "./scopes";
  import { keepPlace, keptPlace, nearestKey } from "./seen-place";
  import {
    CONDITIONS,
    DOC_KINDS,
    LEVELS,
    PAGE_SIZES,
    QUERY_MARK,
    SORTS,
    SOURCES,
    UNITS,
    chapterHits,
    densityBars,
    densityVolumes,
    draftRows,
    formatCount,
    groupChapters,
    matchMode,
    readSegments,
    splitTitles,
    wikiRows,
    withoutAccents,
    type Condition,
    type ResultRow,
    type SearchPreferences,
    type Sort,
    type Unit,
    type WikiRow,
  } from "./results";

  interface Props {
    commands: SearchCommands | null;
    preferences: SearchPreferences;
    hint: SearchHint;
    // Tên nút quay lại: nơi mà `onback` sẽ về (phiếu P-F43).
    backLabel: string;
    onback: () => void;
    onopen: (target: SearchOpenTarget) => void;
    // Nằm trong tab của Soạn thảo: tên ở thanh tab, không có lối rời trang (A1.2 #99, phiếu P-B77).
    embedded?: boolean;
    // Kho đang mở: kho khác thì không nhớ chỗ đang xem.
    vault?: string | null;
    // Quay lại danh sách đã xem thì focus ở dòng đang chọn; tới bằng phím tắt thì ở ô tìm (phiếu P-F39, ca 14).
    focusRow?: boolean;
  }

  let {
    commands,
    preferences = $bindable(),
    hint,
    backLabel,
    onback,
    onopen,
    embedded = false,
    vault = null,
    focusRow = false,
  }: Props = $props();

  // Tần suất chỉ dùng cho mô phỏng tiến độ; P-B29 nhận vòng đời nền thật.
  const SAMPLE_STATUS_INTERVAL_MS = 250;
  const limit = Math.max(...PAGE_SIZES);
  const wikiLimit = 20;

  let scopes = $state.raw<ScopeOption[]>([]);
  // Truyện đang có Quyển ở «Trong».
  let scopesOf = $state<StoryId>();
  let index = $state<SampleIndexStatus | null>(null);
  let data = $state.raw<DraftResults | null>(null);
  // `null` khi Truyện đang tắt Wiki; `total` đếm cả hồ sơ ngoài `limit`.
  let wikiFound = $state.raw<{ rows: WikiRow[]; total: number } | null>(null);
  const wiki = $derived(wikiFound?.rows ?? []);
  let wikiFailed = $state(false);
  let types = $state<WikiType[]>([]);
  let error = $state<unknown>(null);
  let statusError = $state<unknown>(null);
  let retry = $state(0);
  let busyRebuild = $state(false);
  let rebuildOp = $state<ReturnType<typeof newOpId>>();
  let loadedStatus = $state(0);
  let editing = $state<Condition | undefined>();
  let page = $state(1);
  let selectedKey = $state("");
  let segment = $state(0);
  let input = $state<HTMLInputElement>();
  let resultList = $state<HTMLElement>();
  let resultView = $state<{
    revealChapter(key: string): void;
    visibleKeys(): string[];
  }>();
  let filterBar = $state<HTMLElement>();
  // Lượt tìm đã cho ra danh sách đang hiện; khác lượt đang hỏi thì danh sách là của câu cũ.
  let loadedKey = $state("");
  let searching = $state(false);
  let refocusEmpty = false;

  const query = $derived(preferences.query.trim());
  const advanced = $derived(preferences.level === "advanced");
  const unit = $derived(advanced ? preferences.unit : "chapter");
  const sorts = $derived(
    SORTS.filter(
      (sort) =>
        sort === "story" ||
        (!(partial && sort === "count") &&
          (sort === "rank" ? unit !== "volume" : unit !== "segment")),
    ),
  );
  const sort = $derived(
    advanced && sorts.includes(preferences.sort) ? preferences.sort : "story",
  );
  const size = $derived(advanced ? preferences.size : PAGE_SIZES[0]);
  const scope = $derived(
    pickScope(scopes, preferences.scope, preferences.preferCurrentDraft),
  );
  const scopeStory = $derived(scope && storyOf(scope));
  // Truyện không có Quyển thì không có phạm vi nào hẹp hơn để khuyên chọn.
  const canNarrow = $derived(
    scope?.kind === "story" &&
      scopes.some(
        (option) => option.kind === "volume" && storyOf(option) === scopeStory,
      ),
  );
  const mode = $derived(preferences.override ?? matchMode(query));
  const opposite = $derived(mode === "accented" ? "folded" : "accented");
  const activeFilters = $derived(advanced ? preferences.filters : {});
  const activeConditions = $derived(
    CONDITIONS.filter((key) => key in activeFilters),
  );
  const filterCount = $derived(Object.keys(preferences.filters).length);
  const sources = $derived(activeFilters.source ?? SOURCES);
  const docKinds = $derived(
    DOC_KINDS.filter(
      (kind) =>
        activeFilters.doc_kind === undefined ||
        activeFilters.doc_kind.includes(kind),
    ),
  );
  const wantsWiki = $derived(
    Boolean(commands?.findProfiles) && sources.includes("wiki"),
  );
  const searchesDrafts = $derived(
    sources.includes("drafts") && docKinds.length > 0,
  );
  const storyId = $derived(scope?.storyId);
  const searchesWiki = $derived(
    wantsWiki &&
      Boolean(storyId) &&
      !preferences.aliasProfile &&
      activeFilters.wiki_type?.length !== 0,
  );
  const chapterCounts = $derived(
    scope?.kind !== "library" &&
      scope?.kind !== "draft" &&
      docKinds.includes("chapter"),
  );
  const matchSummary = $derived(
    preferences.aliasProfile
      ? t("search.summary.alias_match")
      : t(`search.match.${mode}`),
  );
  const resultSummary = $derived(
    [
      ...(searchesDrafts ? [t(`search.summary.${unit}`)] : []),
      ...(searchesWiki ? [t("search.summary.wiki")] : []),
    ].join(" · ") || t("search.summary.no_sources"),
  );
  const options = $derived({
    source: SOURCES.filter(
      (value) => value !== "wiki" || commands?.findProfiles,
    ).map((value) => ({
      value,
      label: t(`search.source.${value}`),
    })),
    doc_kind: DOC_KINDS.map((value) => ({
      value,
      label: t(`search.doc_kind.${value}`),
    })),
    wiki_type: types.map(({ code }) => ({
      value: code,
      label: typeTitle(code),
    })),
  });
  const visibleConditions = $derived(
    CONDITIONS.filter((key) => key !== "wiki_type" || types.length > 0),
  );
  const split = $derived(data && splitTitles(data));
  const body = $derived(split?.body ?? null);
  const titles = $derived(split?.titles ?? []);
  const pageRows = $derived(body ? draftRows(body, unit, sort) : []);
  const density = $derived(
    body
      ? groupChapters(body.rows).filter((row) => row.hits[0].kind === "chapter")
      : [],
  );
  // Lõi chỉ trả về một phần đoạn khớp khi quá nhiều; lúc đó không ghi số tính từ phần đã đọc.
  // Chỗ duy nhất quyết định; danh sách, dải mật độ và xem nhanh nhận lại kết quả này (phiếu P-F32).
  const segmentsRead = $derived(data ? readSegments(data) : 0);
  const complete = $derived(
    data !== null &&
      !data.counts_capped &&
      segmentsRead >= data.counts.segments,
  );
  const partial = $derived(data !== null && !complete);
  const densityGroups = $derived(
    densityVolumes(densityBars(data?.chapters ?? [], density, complete)),
  );
  const volumeTotals = $derived(
    body && complete
      ? // Nháp có nhóm riêng trong danh sách, không tính vào «Ngoài Quyển».
        draftRows(
          { ...body, rows: body.rows.filter(({ kind }) => kind === "chapter") },
          "volume",
          "story",
        ).filter((row) => row.kind === "volume")
      : [],
  );
  const storyTitle = $derived(
    scopeStory &&
      scopes.find(
        (option) => option.kind === "story" && storyOf(option) === scopeStory,
      )?.title,
  );
  const pages = $derived(Math.max(1, Math.ceil(pageRows.length / size)));
  const currentPage = $derived(Math.min(page, pages));
  const visibleRows = $derived(
    pageRows.slice((currentPage - 1) * size, currentPage * size),
  );
  const rows = $derived<ResultRow[]>([...titles, ...wiki, ...visibleRows]);
  const selected = $derived(
    rows.find((row) => row.key === selectedKey) ??
      visibleRows[0] ??
      titles[0] ??
      wiki[0],
  );
  // Khóa của dòng cấp Đoạn có thêm mã đoạn, nên Chương đang xem lấy từ chính chỗ khớp.
  const viewedChapter = $derived(
    selected && "hits" in selected ? selected.hits[0].hit.source_id : undefined,
  );
  // Cấp Đoạn có mỗi đoạn một dòng, nên k / N và ← → đi theo các đoạn của Chương chứa nó.
  const siblings = $derived(
    !body || !selected || !("hits" in selected)
      ? []
      : selected.kind === "segment"
        ? chapterHits(body.rows, selected.hits[0].hit.source_id)
        : selected.hits,
  );
  const segmentPosition = $derived(
    selected?.kind === "segment" ? siblings.indexOf(selected.hits[0]) : segment,
  );
  const visibleKeys = $derived(resultView?.visibleKeys() ?? []);
  const selectedIndex = $derived(visibleKeys.indexOf(selected?.key ?? ""));
  const canSearch = $derived(
    Boolean(
      commands &&
      scope &&
      query &&
      index &&
      !index.rebuilding &&
      index.index.generation !== null,
    ),
  );
  const searchKey = $derived(
    JSON.stringify([
      query,
      scope?.scope,
      mode,
      preferences.aliasProfile?.aliases,
      searchesDrafts && docKinds,
      searchesWiki && (activeFilters.wiki_type ?? []),
    ]),
  );
  const listKey = $derived(JSON.stringify([searchKey, unit, sort, size]));
  const pending = $derived(canSearch && !error && loadedKey !== searchKey);
  const emptyState = $derived(
    !commands
      ? "unavailable"
      : index?.rebuilding
        ? "rebuilding"
        : index?.index.generation === null
          ? index.index.updating
            ? "building"
            : "missing"
          : !index
            ? "loading"
            : !query
              ? "blank"
              : null,
  );
  const indexState = $derived(
    !commands
      ? "unavailable"
      : !index
        ? "loading"
        : index.rebuilding
          ? "rebuilding"
          : index.index.generation === null
            ? index.index.updating
              ? "building"
              : "missing"
            : index.index.stalled
              ? "stalled"
              : index.index.updating
                ? "updating"
                : "ready",
  );

  function typeTitle(code: string) {
    return (
      types.find((item) => item.code === code)?.title ??
      t(`search.wiki_type.${code}`)
    );
  }

  // Số nằm giữa hai dấu ngăn để riêng phần số được in đậm; câu vẫn là một khóa dịch.
  const NUMBER_MARK = "\u001f";
  function countParts({ counts, counts_capped }: DraftResults) {
    const bold = (value: number | string) =>
      `${NUMBER_MARK}${value}${NUMBER_MARK}`;
    // Chạm trần thì số Chương và số nháp khớp chưa đếm hết, nên không ghi.
    if (counts_capped)
      return t(
        chapterCounts
          ? "search.results.counts_capped"
          : "search.results.counts_drafts_capped",
        {
          segments: bold(formatCount(counts.segments)),
          chapters_in_scope: counts.chapters_in_scope,
        },
      ).split(NUMBER_MARK);
    const text = t(
      !chapterCounts
        ? "search.results.counts_drafts"
        : counts.drafts_matched
          ? "search.results.counts_with_drafts"
          : "search.results.counts",
      {
        segments: bold(counts.segments),
        chapters_matched: bold(counts.chapters_matched),
        chapters_in_scope: counts.chapters_in_scope,
        drafts_matched: bold(counts.drafts_matched),
      },
    );
    return text.split(NUMBER_MARK);
  }

  function switchLabel() {
    return opposite === "folded"
      ? t("search.match.switch_folded", { query: withoutAccents(query) })
      : t("search.match.switch_accented");
  }

  function scopeTitle(option: ScopeOption) {
    if (option.kind === "draft") return t("search.doc_kind.draft");
    return t(`search.scope.${option.kind}`, { title: option.title });
  }

  $effect(() => {
    const adapter = commands;
    const selectedHint = hint;
    if (!adapter) return;
    let current = true;
    const chosen = untrack(() => preferences.scope.storyId);
    void adapter.searchScopes({ ...selectedHint, chosen }).then(
      (next) => {
        if (!current) return;
        scopes = next;
        const part = next.find(
          ({ kind }) => kind === "volume" || kind === "doc",
        );
        // Truyện không có phần nào thì đọc lại một lần ở lượt dưới, kết quả vẫn trống.
        scopesOf = part && storyOf(part);
      },
      (received: unknown) => {
        if (current) error = received;
      },
    );
    return () => {
      current = false;
    };
  });

  // Chọn Truyện khác thì đọc Quyển của Truyện đó.
  $effect(() => {
    void retry;
    const adapter = commands;
    const story = scopeStory;
    if (!adapter || !story || story === scopesOf) return;
    let current = true;
    void adapter.searchStoryScopes({ story_id: story, hint }).then(
      (parts) => {
        if (!current) return;
        scopes = withStoryScopes(scopes, story, parts);
        scopesOf = story;
      },
      (received: unknown) => {
        if (current) error = received;
      },
    );
    return () => {
      current = false;
    };
  });

  $effect(() => {
    const adapter = commands;
    const story = storyId;
    types = [];
    if (!adapter?.wikiTypes || !story) return;
    let current = true;
    void adapter.wikiTypes(story).then(
      (next) => {
        if (current) types = next;
      },
      // Thiếu danh mục thì chỉ thiếu điều kiện Nhãn hồ sơ, không che kết quả ở Bản thảo.
      () => undefined,
    );
    return () => {
      current = false;
    };
  });

  $effect(() => {
    const adapter = commands;
    void loadedStatus;
    if (!adapter) return;
    let current = true;
    let poll: ReturnType<typeof globalThis.setTimeout> | undefined;
    async function readStatus() {
      if (!adapter) return;
      try {
        const next = await adapter.searchStatus({});
        if (!current) return;
        const previous = index;
        // Chỉ kích hoạt tìm lại khi ảnh chụp chỉ mục thực sự đổi trạng thái.
        if (
          !previous ||
          previous.rebuilding !== next.rebuilding ||
          previous.index.updating !== next.index.updating ||
          previous.index.stalled !== next.index.stalled ||
          previous.index.generation !== next.index.generation
        )
          index = next;
        statusError = null;
        // Chưa có chỉ mục thì đợi tiếp: việc dựng có thể bắt đầu sau khi màn mở, dựng xong thì tự tìm.
        if (
          next.rebuilding ||
          next.index.updating ||
          next.index.stalled ||
          next.index.generation === null
        )
          poll = globalThis.setTimeout(
            () => void readStatus(),
            // Đang kẹt thì chờ thưa hơn: lõi chỉ thử lại khi có câu tìm mới (phiếu P-G26).
            next.index.stalled
              ? PARAMS.tim.hoi_lai_khi_ket
              : SAMPLE_STATUS_INTERVAL_MS,
          );
      } catch (received) {
        if (current) statusError = received;
      }
    }
    void readStatus();
    return () => {
      current = false;
      globalThis.clearTimeout(poll);
    };
  });

  $effect(() => {
    void retry;
    const adapter = commands;
    const base = scope;
    const status = index;
    const text = query;
    const aliases = preferences.aliasProfile?.aliases;
    const matching = mode;
    const kinds = docKinds;
    const labels = [...(activeFilters.wiki_type ?? [])];
    const showDrafts = searchesDrafts;
    const showWiki = searchesWiki;
    const key = searchKey;
    error = null;
    if (
      !adapter ||
      !base ||
      !status ||
      status.rebuilding ||
      status.index.generation === null ||
      !text
    ) {
      data = null;
      wikiFound = null;
      loadedKey = "";
      return;
    }
    let current = true;
    void Promise.all([
      showDrafts
        ? adapter.searchQuery({
            query: text,
            scope: base.scope,
            limit,
            doc_kinds: kinds,
            matchMode: matching,
            aliases,
          })
        : null,
      showWiki && base.storyId
        ? findProfiles(adapter, {
            scope_id: base.storyId,
            // Lõi xét có dấu hay không theo chính chữ gửi lên, như `searchQuery` ở cầu thật.
            text: matching === "folded" ? withoutAccents(text) : text,
            types: labels,
            limit: wikiLimit,
          })
        : null,
    ]).then(
      ([drafts, profiles]) => {
        if (!current) return;
        const focusInList = resultList?.contains(
          globalThis.document.activeElement,
        );
        // Trang và dòng chọn trong lúc chờ thuộc danh sách của câu cũ.
        if (loadedKey && loadedKey !== key) resetPosition();
        data = drafts;
        wikiFailed = profiles === undefined;
        wikiFound = profiles
          ? { rows: wikiRows(profiles.items), total: profiles.total }
          : null;
        loadedKey = key;
        returnToSeen();
        if (focusInList) void restoreFocus(() => input);
      },
      (received: unknown) => {
        if (!current) return;
        error = received;
        data = null;
        wikiFound = null;
        loadedKey = "";
      },
    );
    return () => {
      current = false;
    };
  });

  // Không tìm được hồ sơ thì kết quả ở Bản thảo vẫn hiện; trả `undefined` để màn nói rõ.
  const findProfiles = (
    { findProfiles: find }: SearchCommands,
    req: Parameters<NonNullable<SearchCommands["findProfiles"]>>[0],
  ) => find?.(req).catch(() => undefined) ?? null;

  $effect(() => {
    if (!pending) {
      searching = false;
      return;
    }
    const timer = globalThis.setTimeout(
      () => (searching = true),
      PARAMS.tim.hien_dang_tim,
    );
    return () => globalThis.clearTimeout(timer);
  });

  // «Dựng chỉ mục», «Thử lại» biến mất khi trạng thái đổi, có thể sau lần bấm một lúc.
  $effect(() => {
    void statusError;
    void error;
    void emptyState;
    if (refocusEmpty)
      void restoreFocus(() => {
        refocusEmpty = false;
        return input;
      });
  });

  // Vào màn là gõ được ngay; câu cũ chọn sẵn để gõ đè.
  export function focusQuery() {
    input?.focus();
    input?.select();
  }
  onMount(focusQuery);

  // Chỗ đang xem lúc rời trang. Phạm vi đọc dần nên thử lại tới khi gặp đúng danh sách đó.
  let returned = false;
  function returnToSeen() {
    const place = keptPlace(vault, listKey);
    if (!place || returned) return;
    returned = true;
    const key = nearestKey(
      place,
      rows.length === 0
        ? []
        : [...titles, ...wiki, ...pageRows].map((row) => row.key),
    );
    if (key === null) return;
    const index = pageRows.findIndex((row) => row.key === key);
    if (index >= 0) page = Math.floor(index / size) + 1;
    selectedKey = key;
    segment = key === place.selected ? place.segment : 0;
    // Tác giả đã sang chỗ khác, hay đã sửa câu tìm trong lúc chờ, thì để yên.
    if (focusRow && globalThis.document.activeElement === input)
      focusResult(key);
  }
  $effect(() => {
    if (loadedKey !== searchKey || !selected) return;
    const place = {
      vault,
      list: listKey,
      keys: [...titles, ...wiki, ...pageRows].map((row) => row.key),
      selected: selected.key,
      segment,
    };
    return () => keepPlace(place);
  });

  function searchWider(kind: "story" | "library") {
    preferences.scope = { kind, key: null };
    preferences.preferCurrentDraft = false;
    resetPosition();
    void restoreFocus(() => input);
  }

  // Nút vừa bấm đã rời màn thì focus rơi về trang: đưa tới phần vừa đổi. Tác giả đã sang chỗ khác thì để yên.
  async function restoreFocus(target: () => HTMLElement | null | undefined) {
    await tick();
    const { document } = globalThis;
    if (document.activeElement === document.body) target()?.focus();
  }

  const addCondition = () =>
    filterBar?.querySelector<HTMLElement>('[aria-haspopup="menu"]');

  function resetPosition() {
    page = 1;
    selectedKey = "";
    segment = 0;
  }

  function writeQuery(text: string) {
    if (preferences.query === text && !preferences.aliasProfile) return;
    // Gõ câu mới thì xem từ đầu, kể cả khi gõ lại đúng câu cũ.
    returned = true;
    preferences.query = text;
    preferences.override = null;
    preferences.aliasProfile = null;
    resetPosition();
  }

  function clearQuery() {
    writeQuery("");
    input?.focus();
  }

  function switchMode() {
    if (preferences.aliasProfile) {
      writeQuery(preferences.query);
      void restoreFocus(() => input);
      return;
    }
    preferences.override = opposite;
    resetPosition();
    void restoreFocus(() => input);
  }

  function updateFilter(key: Condition, value: string[]) {
    preferences.filters = { ...preferences.filters, [key]: value };
    resetPosition();
  }

  function removeFilter(key: Condition) {
    const remaining = { ...preferences.filters };
    delete remaining[key];
    preferences.filters = remaining;
    editing = undefined;
    resetPosition();
    void restoreFocus(addCondition);
  }

  function clearFilters() {
    preferences.filters = {};
    editing = undefined;
    resetPosition();
    void restoreFocus(addCondition);
  }

  async function rebuild() {
    if (!commands?.searchIndexRebuild || busyRebuild) return;
    refocusEmpty = true;
    busyRebuild = true;
    rebuildOp ??= newOpId();
    try {
      await commands.searchIndexRebuild({ op_id: rebuildOp });
      rebuildOp = undefined;
      loadedStatus += 1;
    } catch (received) {
      statusError = received;
    } finally {
      busyRebuild = false;
    }
  }

  function select(row: ResultRow, nextSegment = 0) {
    selectedKey = row.key;
    segment = nextSegment;
  }

  function resultButton(key: string | undefined) {
    const buttons = resultList?.querySelectorAll<HTMLButtonElement>(
      "[data-search-result]",
    );
    return Array.from(buttons ?? []).find(
      (button) => button.dataset.searchResult === key,
    );
  }

  function focusResult(key: string) {
    void tick().then(() => resultButton(key)?.focus());
  }

  function showChapter(key: string, focus = true) {
    if (!body) return;
    preferences.unit = "chapter";
    const index = draftRows(body, "chapter", sort).findIndex(
      (item) => item.key === key,
    );
    if (index < 0) return;
    page = Math.floor(index / size) + 1;
    selectedKey = key;
    segment = 0;
    // Đổi trang và cấp kết quả trước, mở nhóm xong rồi mới tìm nút để đặt focus.
    void tick().then(() => {
      resultView?.revealChapter(key);
      if (focus) focusResult(key);
    });
  }

  function stepSegment(delta: number) {
    const target = siblings[segmentPosition + delta];
    if (!target) return;
    if (unit !== "segment") {
      segment += delta;
      return;
    }
    const position = pageRows.findIndex(
      (row) => "hits" in row && row.hits[0] === target,
    );
    if (position < 0) return;
    const { key } = pageRows[position];
    const focusInList = resultList?.contains(globalThis.document.activeElement);
    page = Math.floor(position / size) + 1;
    selectedKey = key;
    void tick().then(() => {
      const row = resultButton(key);
      if (focusInList) row?.focus();
      row?.scrollIntoView({ block: "nearest" });
    });
  }

  function stepResult(delta: number, fromKey = selected?.key) {
    const buttons = Array.from(
      resultList?.querySelectorAll<HTMLButtonElement>("[data-search-result]") ??
        [],
    );
    const index = buttons.findIndex(
      (button) => button.dataset.searchResult === fromKey,
    );
    const next = buttons[index + delta];
    const row = rows.find((item) => item.key === next?.dataset.searchResult);
    if (!row) return;
    select(row);
    next?.focus();
  }

  // → ở một đoạn trích sang đoạn trích kế; con trỏ đi theo, kể cả tới đoạn chưa hiện trong danh sách.
  function stepExcerpt(excerpt: HTMLElement, delta: number) {
    if (!selected || !("hits" in selected)) return;
    const { hits, key } = selected;
    const next =
      excerptButtons().findIndex((button) => button === excerpt) + delta;
    if (!hits[next]) return;
    segment = next;
    void tick().then(() => {
      if (selected?.key === key) excerptButtons()[next]?.focus();
    });
  }

  const excerptButtons = () =>
    Array.from(
      resultList?.querySelectorAll<HTMLElement>("[data-search-segment]") ?? [],
    );

  function searchKeys(event: KeyboardEvent) {
    if (event.isComposing || event.defaultPrevented) return;
    // Hộp đang mở trên trang (như «Ghi ý») tự nhận phím của nó; Esc chỉ đóng hộp, trang ở lại (phiếu P-F45).
    if (globalThis.document.querySelector("dialog[open]")) return;
    if (event.key === "Escape") {
      if (embedded) return;
      event.preventDefault();
      onback();
      return;
    }
    // Shift bôi chữ, Alt là Lùi và Tới của cửa sổ.
    if (event.shiftKey || event.altKey || event.ctrlKey || event.metaKey)
      return;
    if (!(event.target instanceof HTMLElement)) return;
    const vertical = event.key === "ArrowUp" || event.key === "ArrowDown";
    if (!vertical && event.key !== "ArrowLeft" && event.key !== "ArrowRight")
      return;
    const delta =
      event.key === "ArrowDown" || event.key === "ArrowRight" ? 1 : -1;
    // Xem nhanh chỉ lấy ← →; ↑ ↓ để cuộn chữ.
    if (event.target.closest("[data-search-preview]")) {
      if (vertical) return;
      event.preventDefault();
      stepSegment(delta);
      return;
    }
    const rowButton = event.target.closest<HTMLElement>("[data-search-result]");
    if (!rowButton && !event.target.closest("[data-search-excerpts]")) return;
    event.preventDefault();
    if (vertical) {
      stepResult(delta, rowButton?.dataset.searchResult);
      return;
    }
    const excerpt = event.target.closest<HTMLElement>("[data-search-segment]");
    if (excerpt) stepExcerpt(excerpt, delta);
    else if (rowButton) {
      const row = rows.find(
        (item) => item.key === rowButton.dataset.searchResult,
      );
      if (row && row.key !== selected?.key) select(row);
      stepSegment(delta);
    }
  }

  function useAliases(row: WikiRow) {
    const { title, other_names } = row.match;
    preferences.query = title;
    preferences.aliasProfile = {
      title,
      aliases: other_names.map(({ text }) => text),
    };
    preferences.override = null;
    resetPosition();
    input?.focus();
  }

  function goToPage(next: number) {
    page = next;
    selectedKey = "";
    segment = 0;
    if (resultList) resultList.scrollTop = 0;
  }
</script>

<svelte:window onkeydown={searchKeys} />

<section
  class="search-page"
  data-search-page
  aria-label={embedded ? t("search.title") : undefined}
  aria-labelledby={embedded ? undefined : "search-title"}
>
  <header class="header" data-search-header>
    {#if !embedded}
      <h1 id="search-title">{t("search.title")}</h1>
    {/if}
    <SegmentedControl
      label={t("search.level.label")}
      value={preferences.level}
      options={LEVELS.map((value) => ({
        value,
        label: t(`search.level.${value}`),
      }))}
      variant="joined"
      onchange={(value: SearchPreferences["level"]) => {
        preferences.level = value;
        editing = undefined;
        resetPosition();
      }}
    />
    {#if !embedded}
      <button
        type="button"
        class="back"
        title={t("search.back_hint")}
        onclick={onback}
      >
        {backLabel}
      </button>
    {/if}
  </header>

  <div class="query" role="search">
    <span aria-hidden="true" class="query-icon">
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.8"
      >
        <circle cx="10.5" cy="10.5" r="6.5" /><path d="m15.5 15.5 5 5" />
      </svg>
    </span>
    <input
      type="search"
      bind:this={input}
      value={preferences.query}
      class:with-alias={preferences.aliasProfile !== null}
      aria-label={t("search.query.label")}
      placeholder={t("search.query.placeholder")}
      oninput={(event) => writeQuery(event.currentTarget.value)}
    />
    {#if preferences.aliasProfile}
      <span class="alias" aria-hidden="true">
        <strong>{preferences.query}</strong><small>
          {t("search.query.aliases", {
            count: preferences.aliasProfile.aliases.length,
          })}
        </small>
      </span>
    {/if}
    {#if preferences.query}
      <button
        type="button"
        aria-label={t("search.query.clear")}
        class="clear"
        onclick={clearQuery}
      >
        ✕
      </button>
    {/if}
  </div>
  <div class="controls">
    <div class="control">
      <span>{t("search.scope.label")}</span>
      <Dropdown
        label={t("search.scope.label")}
        variant="field"
        value={scope?.key ?? ""}
        disabled={!scopes.length}
        options={scopes.map((option) => ({
          value: option.key,
          label: scopeTitle(option),
          indented: option.kind === "volume" || option.kind === "doc",
          description:
            option.kind === "draft" ||
            (option.kind === "story" && !option.current)
              ? undefined
              : t(`search.scope.${option.kind}_detail`),
        }))}
        onchange={(value) => {
          const next = scopes.find((option) => option.key === value);
          if (next) {
            preferences.scope = choiceOf(next);
            preferences.preferCurrentDraft = false;
          }
          editing = undefined;
          resetPosition();
        }}
      />
    </div>
    <div class="control matching">
      {#if query}
        <span class="mode">
          {preferences.aliasProfile
            ? t("search.match.alias")
            : t(
                `search.match.${mode}_${preferences.override ? "chosen" : "natural"}`,
              )}
        </span>
      {/if}
      {#if query && (preferences.aliasProfile || opposite === "folded")}
        {@const label = preferences.aliasProfile
          ? t("search.match.return_to_text")
          : switchLabel()}
        <button
          type="button"
          class="link switch"
          title={label}
          onclick={switchMode}
        >
          {label}
        </button>
      {/if}
    </div>
    <span class="index" role="status" data-index-status data-state={indexState}>
      <i aria-hidden="true"></i>{t(`search.index.${indexState}`)}
    </span>
  </div>

  {#if advanced}
    <div
      class="filters"
      role="group"
      bind:this={filterBar}
      aria-label={t("search.filters.label")}
    >
      <span>{t("search.filters.label")}</span>
      {#each activeConditions.filter( (key) => visibleConditions.includes(key) ) as key (key)}
        <ConditionChip
          label={t(`search.filters.${key}`)}
          options={options[key]}
          value={preferences.filters[key] ?? []}
          filterable={key === "wiki_type"}
          editing={editing === key}
          onopen={(open) => (editing = open ? key : undefined)}
          onchange={(value: string[]) => updateFilter(key, value)}
          onremove={() => removeFilter(key)}
        />
      {/each}
      <MenuButton
        label={t("search.filters.add")}
        variant="ghost"
        items={visibleConditions.map((key) => ({
          id: key,
          label: t(`search.filters.${key}`),
          // Hai nhóm của B5: điều kiện của Bản thảo, rồi điều kiện của Hồ sơ Wiki.
          heading:
            key === "source"
              ? t("search.source.drafts")
              : key === "wiki_type"
                ? t("search.source.wiki")
                : undefined,
          detail:
            key === "wiki_type"
              ? t("search.filters.wiki_type_detail")
              : options[key].map(({ label }) => label).join(", "),
          disabled: key in preferences.filters,
          shortcut:
            key in preferences.filters ? t("search.filters.added") : undefined,
        }))}
        onselect={(id) => {
          const key = CONDITIONS.find((condition) => condition === id);
          if (key) {
            updateFilter(
              key,
              options[key].map(({ value }) => value),
            );
            editing = key;
          }
        }}
      />
      <span class="spacer"></span>
      {#if activeConditions.length}
        <button type="button" class="link" onclick={clearFilters}>
          {t("search.filters.clear")}
        </button>
      {/if}
    </div>
    <div class="controls display">
      <div class="control">
        <span>{t("search.unit.label")}</span>
        <SegmentedControl
          label={t("search.unit.label")}
          value={unit}
          options={UNITS.map((value) => ({
            value,
            label: t(`search.unit.${value}`),
          }))}
          variant="joined"
          onchange={(value: Unit) => {
            preferences.unit = value;
            resetPosition();
          }}
        />
      </div>
      <div class="control">
        <span>{t("search.sort.label")}</span>
        <SegmentedControl
          label={t("search.sort.label")}
          value={sort}
          options={sorts.map((value) => ({
            value,
            label: t(`search.sort.${value}`),
          }))}
          variant="joined"
          onchange={(value: Sort) => {
            preferences.sort = value;
            resetPosition();
          }}
        />
      </div>
    </div>
  {/if}
  {#if !advanced && filterCount > 0}
    <div class="banner" role="status">
      <span>{t("search.filters.suspended", { count: filterCount })}</span>
      <Button
        label={t("search.filters.resume")}
        onclick={() => {
          preferences.level = "advanced";
          resetPosition();
          void restoreFocus(addCondition);
        }}
      />
    </div>
  {/if}
  {#if indexState === "updating" || indexState === "stalled"}
    <div class="banner" role="status">
      {t(`search.index.${indexState}_note`)}
    </div>
  {/if}

  <div class="grid" data-search-grid>
    {#if statusError || error}
      <div class="empty failed" data-search-empty>
        <ErrorState error={statusError || error} />
        <Button
          label={t("search.retry")}
          onclick={() => {
            refocusEmpty = true;
            if (statusError) loadedStatus += 1;
            else retry += 1;
          }}
        />
        {#if indexState === "missing" && statusError && commands?.searchIndexRebuild}
          <Button
            label={t("search.index.build")}
            busy={busyRebuild}
            onclick={() => void rebuild()}
          />
        {/if}
      </div>
    {:else if emptyState}
      <div class="empty" data-search-empty role="status">
        <h2>{t(`search.empty.${emptyState}`)}</h2>
        <p>
          {t(
            emptyState === "missing" && !commands?.searchIndexRebuild
              ? "search.empty.missing_auto_detail"
              : `search.empty.${emptyState}_detail`,
          )}
        </p>
        {#if emptyState === "rebuilding" || emptyState === "building"}
          <progress aria-label={t(`search.index.${emptyState}`)}></progress>
          {#if !embedded}
            <Button label={backLabel} onclick={onback} />
          {/if}
        {:else if emptyState === "missing"}
          {#if commands?.searchIndexRebuild}
            <Button
              variant="primary"
              label={t("search.index.build")}
              busy={busyRebuild}
              onclick={() => void rebuild()}
            />
          {/if}
          <Button
            label={t("search.retry")}
            onclick={() => {
              refocusEmpty = true;
              loadedStatus += 1;
            }}
          />
        {/if}
      </div>
    {:else if scope && commands}
      <div class="column" data-search-column>
        <dl class="summary" aria-label={t("search.summary.label")}>
          <div>
            <dt>{t("search.summary.query")}</dt>
            <dd>
              <QueryLine
                text={t(
                  preferences.aliasProfile
                    ? "search.summary.alias_query"
                    : "search.summary.text_query",
                  { query: QUERY_MARK },
                )}
                {query}
              />
            </dd>
          </div>
          <div>
            <dt>{t("search.summary.scope")}</dt>
            <dd>
              {t("search.summary.scope_main", { scope: scopeTitle(scope) })}
            </dd>
          </div>
          <div>
            <dt>{t("search.summary.match")}</dt>
            <dd>{matchSummary}</dd>
          </div>
          <div>
            <dt>{t("search.summary.result")}</dt>
            <dd>{resultSummary}</dd>
          </div>
        </dl>
        {#if searching}
          <p class="counts" role="status">
            <QueryLine
              text={t("search.results.searching", { query: QUERY_MARK })}
              {query}
            />
          </p>
        {:else if data || wiki.length || !searchesDrafts}
          <p class="counts">
            {#if data}<span>
                {#each countParts(data) as part, index (index)}{#if index % 2}<strong>
                      {part}
                    </strong>{:else}{part}{/if}{/each}
              </span>{/if}
            {#if wantsWiki && !storyId}
              <span>
                {t("search.results.wiki_not_applicable", {
                  scope: scopeTitle(scope),
                })}
              </span>
            {:else if wikiFailed}
              <span>{t("search.results.wiki_failed")}</span>
            {:else if wikiFound}
              <span>
                {t("search.results.wiki_total", { count: wikiFound.total })}
              </span>
            {/if}
          </p>
        {/if}
        {#if data && partial && !searching}
          <p class="partial" role="status">
            {t(
              `search.results.partial${data.counts_capped ? "_capped" : ""}${canNarrow ? "" : "_only"}`,
              {
                shown: segmentsRead,
                total: data.counts_capped
                  ? formatCount(data.counts.segments)
                  : data.counts.segments,
              },
            )}
          </p>
        {/if}
        {#if advanced && density.length}
          <SearchDensity
            chapters={density}
            volumes={densityGroups}
            viewedKey={viewedChapter}
            matched={data && !data.counts_capped
              ? {
                  count: data.counts.chapters_matched,
                  total: data.counts.chapters_in_scope,
                }
              : undefined}
            {complete}
            {storyTitle}
            stale={searching}
            onchapter={showChapter}
          />
        {/if}
        <section
          class="results"
          class:stale={searching}
          aria-busy={pending}
          aria-label={t("search.results.label")}
          bind:this={resultList}
        >
          {#if rows.length}
            <SearchResults
              bind:this={resultView}
              {titles}
              {wiki}
              wikiTotal={wikiFound?.total ?? 0}
              drafts={visibleRows}
              {selected}
              {segment}
              groupByVolume={unit === "chapter" && sort === "story"}
              {chapterCounts}
              segments={data?.counts.segments}
              segmentsCapped={data?.counts_capped}
              {complete}
              {volumeTotals}
              onselect={select}
              onchapter={showChapter}
              {typeTitle}
            />
          {:else if !pending && (data || !searchesDrafts)}
            <div class="no-hits" role="status">
              <strong>
                <QueryLine
                  text={t(
                    advanced && filterCount
                      ? "search.results.none_conditions"
                      : "search.results.none",
                    {
                      query: QUERY_MARK,
                      scope: scopeTitle(scope),
                      count: filterCount,
                    },
                  )}
                  {query}
                />
              </strong>
              <div class="empty-actions">
                {#if scope.kind === "draft"}<Button
                    label={t("search.empty.all_drafts")}
                    onclick={() => searchWider("library")}
                  />{:else if scope.kind !== "story" && scopes.some(({ kind }) => kind === "story")}<Button
                    label={t("search.empty.whole_story")}
                    onclick={() => searchWider("story")}
                  />{/if}
                {#if !preferences.aliasProfile && mode === "accented"}<span
                    class="switch"
                    title={switchLabel()}
                  >
                    <Button label={switchLabel()} onclick={switchMode} />
                  </span>{/if}
                {#if advanced && activeConditions.length}<Button
                    label={t("search.filters.clear")}
                    onclick={clearFilters}
                  />{/if}
              </div>
              <SearchElsewhere {query} owner={scope.owner} />
            </div>
          {/if}
        </section>
        {#if pages > 1 || (advanced && pageRows.length > PAGE_SIZES[0])}
          <div class="pager" class:stale={searching}>
            {#if pages > 1}
              <Pagination
                label={t("search.results.pagination")}
                summary={t(
                  complete
                    ? "search.results.page_range"
                    : "search.results.page_range_partial",
                  {
                    first: (currentPage - 1) * size + 1,
                    last: Math.min(currentPage * size, pageRows.length),
                    total: pageRows.length,
                  },
                )}
                page={currentPage}
                {pages}
                onchange={goToPage}
              />
            {/if}
            {#if advanced}
              <div class="control size">
                <span>{t("search.size")}</span>
                <SegmentedControl
                  label={t("search.size")}
                  value={String(size)}
                  options={PAGE_SIZES.map((value) => ({
                    value: String(value),
                    label: String(value),
                  }))}
                  variant="joined"
                  onchange={(value) => {
                    preferences.size = Number(value);
                    resetPosition();
                  }}
                />
              </div>
            {/if}
          </div>
        {/if}
      </div>
      <SearchPreview
        {commands}
        row={selected}
        {segment}
        {chapterCounts}
        {complete}
        {storyTitle}
        position={segmentPosition}
        length={siblings.length}
        first={!visibleKeys[selectedIndex - 1]}
        last={!visibleKeys[selectedIndex + 1]}
        locked={pending}
        stale={searching}
        onstay={() =>
          void restoreFocus(() => resultButton(selected?.key) ?? input)}
        onsegment={stepSegment}
        onresult={stepResult}
        onmentions={useAliases}
        onchapter={showChapter}
        {typeTitle}
        {onopen}
      />
    {/if}
  </div>

  <footer class="status-bar">
    <span>
      {t("search.footer.scope", {
        scope: scope ? scopeTitle(scope) : t("search.title"),
      })}
    </span>
    <span class="index-state" data-state={indexState}>
      <i aria-hidden="true"></i>{t(`search.index.${indexState}`)}
    </span>
  </footer>
</section>

<style>
  .search-page {
    --search-gap: calc(var(--space-4) + var(--space-1) / 2);
    --search-inset: calc(var(--space-5) + var(--space-1));
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    min-inline-size: 0;
    block-size: calc(100dvh - var(--frame-height));
    overflow: auto;
    padding: calc(var(--space-4) + var(--space-1)) var(--search-inset) 0;
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
  }
  .header,
  .controls,
  .control,
  .filters,
  .banner {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .header {
    gap: var(--space-3);
  }
  h1 {
    flex: 1;
    margin: 0;
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
  }
  .query {
    position: relative;
    display: flex;
    align-items: center;
    margin-block-start: var(--space-3);
  }
  .query-icon {
    position: absolute;
    inset-inline-start: calc(var(--space-3) + var(--space-1) / 2);
    inline-size: calc(var(--space-4) + var(--space-1));
    color: var(--color-text-muted);
    pointer-events: none;
  }
  .query-icon svg {
    display: block;
  }
  .query input {
    appearance: none;
    box-sizing: border-box;
    inline-size: 100%;
    block-size: calc(var(--space-6) + var(--space-3) + var(--space-1) / 2);
    padding: 0 var(--space-7) 0 calc(var(--space-6) + var(--space-3));
    border: var(--selected-ring-width) solid var(--color-control-line);
    border-radius: var(--space-3);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: calc(var(--font-size-body) + var(--space-1) / 2);
  }
  .query input::-webkit-search-cancel-button {
    display: none;
  }
  .query input.with-alias:not(:focus) {
    color: transparent;
  }
  .query input:focus ~ .alias {
    display: none;
  }
  .alias {
    position: absolute;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    inset-inline: calc(var(--space-6) + var(--space-3)) var(--space-7);
    overflow: hidden;
    white-space: nowrap;
    pointer-events: none;
  }
  .alias strong,
  .mode {
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-chip);
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }
  .mode {
    display: inline-flex;
    align-items: center;
    box-sizing: border-box;
    min-block-size: calc(var(--control-height) - var(--space-1));
  }
  .query input:focus-visible,
  .clear:focus-visible,
  .link:focus-visible,
  .back:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
  .back {
    min-block-size: var(--control-height);
    padding-inline: var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    max-inline-size: min(100%, calc(var(--space-8) * 5));
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: pointer;
  }
  .back:hover {
    background: var(--color-selected);
  }
  .clear {
    position: absolute;
    inset-inline-end: var(--space-2);
    inline-size: var(--control-height);
    block-size: var(--control-height);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }
  .clear:hover {
    background: var(--color-selected);
  }
  .controls {
    gap: var(--space-2) var(--search-gap);
    margin-block-start: calc(var(--space-2) + var(--space-1) / 2);
    font-size: var(--font-size-secondary);
    color: var(--color-text-muted);
  }
  .control {
    min-inline-size: 0;
    max-inline-size: 100%;
  }
  .link {
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-weight: var(--font-weight-strong);
    text-decoration: underline;
    cursor: pointer;
  }
  .switch {
    max-inline-size: 100%;
  }
  /* Câu dài không đẩy trạng thái chỉ mục xuống dòng ở 1.100 px: hàng chỉ tính chỗ theo `inline-size`, rồi nút giãn vào
     phần còn trống. Tính theo độ dài câu thì phông rộng hơn là tràn hàng. */
  .control.matching {
    flex: 1 1 auto;
  }
  .link.switch {
    flex: 1 1 auto;
    inline-size: calc(var(--space-8) * 1.5);
    max-inline-size: max-content;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .index {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: calc(var(--control-height) - var(--space-1));
    margin-inline-start: auto;
    padding-inline: var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-pill);
    background: var(--color-paper);
  }
  .index-state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  .index i,
  .index-state i {
    box-sizing: border-box;
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-pill);
  }
  .index[data-state="ready"] i,
  .index-state[data-state="ready"] i {
    background: var(--color-accent);
  }
  .filters,
  .banner {
    margin-block-start: calc(var(--space-2) + var(--space-1) / 2);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
    color: var(--color-text-muted);
  }
  .banner {
    justify-content: space-between;
  }
  .spacer {
    flex: 1;
  }
  .display {
    gap: var(--space-2) var(--space-4);
    margin-block-start: var(--space-2);
  }
  .grid {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1.08fr) minmax(0, 1fr);
    gap: var(--search-gap);
    min-block-size: calc(var(--space-8) * 3);
    margin-block: var(--space-3);
  }
  .column {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    min-block-size: 0;
  }
  /* Bốn cấp chảy nối nhau như chữ: ghi thêm «bản chính hiện tại» không lấy thêm dòng của danh sách ở 1.100 px. */
  .summary {
    margin: 0;
    padding: var(--space-2);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }
  .summary div {
    display: inline;
    margin-inline-end: var(--space-2);
  }
  dt {
    display: inline;
    margin-inline-end: var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    text-transform: uppercase;
  }
  dd {
    display: inline;
    margin: 0;
  }
  .counts strong {
    color: var(--color-text);
    font-weight: var(--font-weight-strong);
  }
  .counts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-2);
    margin: 0;
    padding: var(--space-2) 0;
    font-size: var(--font-size-secondary);
    color: var(--color-text-muted);
  }
  .partial {
    margin: 0;
    padding-block-end: var(--space-2);
    font-size: var(--font-size-secondary);
  }
  .stale {
    opacity: 0.55;
  }
  .pager {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    justify-content: flex-end;
    gap: var(--space-1) var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }
  .pager > :global(nav) {
    flex: 1;
  }
  .size {
    padding-block-start: var(--space-2);
  }
  .results {
    flex: 1;
    min-block-size: 0;
    overflow: auto;
    padding-inline-end: var(--space-1);
    scrollbar-gutter: stable;
  }
  .empty,
  .no-hits {
    box-sizing: border-box;
    border: var(--border-width) dashed var(--color-control-line);
    border-radius: var(--radius-panel);
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }
  .empty {
    grid-column: 1 / -1;
    align-self: start;
    justify-self: center;
    inline-size: min(100%, calc(var(--content-max-width) / 2));
    margin-block-start: var(--space-6);
    padding: var(--space-6);
    text-align: center;
  }
  .failed {
    display: grid;
    justify-items: center;
    gap: var(--space-3);
  }
  .empty h2 {
    margin: 0;
    color: var(--color-text);
    font-size: var(--font-size-writing);
  }
  .empty progress {
    display: block;
    inline-size: min(100%, calc(var(--space-6) * 10));
    block-size: calc(var(--space-2) - var(--space-1) / 2);
    margin: var(--space-3) auto;
    accent-color: var(--color-accent);
  }
  .no-hits {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1);
    padding: var(--space-4);
  }
  .no-hits strong {
    color: var(--color-text);
  }
  .empty-actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-block-start: var(--space-2);
  }
  .status-bar {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    box-sizing: border-box;
    min-block-size: var(--status-bar-height);
    margin-inline: calc(-1 * var(--search-inset));
    padding: var(--space-1) var(--space-3);
    border-block-start: var(--border-width) solid var(--color-line);
    background: var(--color-bg-side);
    overflow-wrap: anywhere;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  @media (width < 840px) {
    .search-page {
      block-size: auto;
      min-block-size: calc(100dvh - var(--frame-height));
      --search-inset: var(--space-3);
    }
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
    .results {
      max-block-size: calc(var(--space-8) * 5);
    }
    .index {
      margin-inline-start: 0;
    }
  }

  @media (forced-colors: active) {
    .index-state i {
      forced-color-adjust: none;
      border-color: CanvasText;
    }

    .index-state[data-state="ready"] i {
      background: CanvasText;
    }
  }
</style>
