<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { IdeaGetRes } from "../../types/gen/IdeaGetRes";
  import type { IdeaSummary } from "../../types/gen/IdeaSummary";
  import type { IdeaCursor } from "../../types/gen/IdeaCursor";
  import type { IdeaTag } from "../../types/gen/IdeaTag";
  import type { IdeaUseItem } from "../../types/gen/IdeaUseItem";
  import type { Story } from "../../types/gen/Story";
  import type { OpId } from "../../types/gen/OpId";
  import type { LibraryId } from "../../types/gen/LibraryId";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EditableTitle from "../../ui/basic/EditableTitle.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { DEFAULT_PAGE_SIZE, LIFECYCLE_FILTERS, USE_FILTERS } from "./ideas";
  import CaptureDialog from "./CaptureDialog.svelte";
  import ChangeProblem from "./ChangeProblem.svelte";
  import { captureDesk, readScopes } from "./capture-desk.svelte";
  import IdeaDraft from "./IdeaDraft.svelte";
  import {
    IdeaChanges,
    type Change,
    type ChangeKind,
  } from "./idea-changes.svelte";
  import { IdeaEditor, message } from "./idea-editor.svelte";
  import { ideaLines, storyName, summaryLines, useSummaryLine } from "./labels";
  import ReadProblem from "./ReadProblem.svelte";
  import TagChips from "./TagChips.svelte";
  import TagNameDialog from "./TagNameDialog.svelte";
  import VaultTagManager from "./VaultTagManager.svelte";
  import VaultUses from "./VaultUses.svelte";
  import { noteOff } from "./undo";

  import type { FeatureViewProps } from "../../shell/registry";
  import {
    registerPendingSave,
    type SaveOutcome,
  } from "../../workspace/pending-saves";
  import type { Captured } from "../../workspace/idea-capture.svelte";
  import { answered } from "../../workspace/idea-writes";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import { guardIdeas } from "./leave";
  import { paintPart } from "../../shell/first-paint.svelte";
  import { remembered } from "../../shell/session-memory";
  let root: HTMLDivElement;
  let embedded = $state(false);
  let { params, onback }: FeatureViewProps = $props();
  const api = appCommands();
  const desk = captureDesk(api);
  const readonly = $derived(api.readOnly());
  // `?q=`: câu mang theo từ «Tìm trong Ý tưởng» ở Tìm kiếm (phiếu P-F43). Dùng xong thì bỏ khỏi địa chỉ như bên Wiki, để
  // quay lại trang không gặp lại câu tác giả đã đổi.
  function takeQuery() {
    const query = params.get("q");
    if (query === null) return "";
    params.delete("q");
    const rest = params.toString();
    const [place] = globalThis.location.hash.split("?");
    globalThis.history.replaceState(
      globalThis.history.state,
      "",
      rest ? `${place}?${rest}` : place,
    );
    return query;
  }
  // Đã xem trong phiên thì hiện ngay danh sách, bộ lọc lần trước rồi đọc lại ngầm (phiếu P-E79). Ý đang mở chỉ giữ
  // mã, nội dung luôn đọc lại.
  interface Seen {
    readonly library: LibraryId | null;
    readonly stories: Story[];
    readonly scope: string;
    readonly life: string;
    readonly use: string;
    readonly tag: string;
    readonly text: string;
    readonly tags: string[];
    readonly items: IdeaSummary[];
    readonly next: IdeaCursor | null;
    readonly total: number;
    readonly updating: boolean;
    // Bộ lọc của chính các hàng đang giữ: rời trang giữa lúc đổi bộ lọc thì hai thứ khác nhau.
    readonly shownKey: string;
    readonly anyArchived: boolean;
    readonly openId: string | null;
  }
  const memory = remembered<Seen>(api, "ideas.list");
  // Có câu mang theo thì bắt đầu từ câu đó, không lấy bộ lọc lần trước.
  const carried = untrack(takeQuery);
  const seen = carried === "" ? memory.data : null;
  const settleScopes = paintPart();
  const settleList = paintPart(seen !== null);
  const settleDetail = paintPart();
  let listed = $state(seen !== null);
  let stories = $state.raw<Story[]>(seen?.stories ?? []),
    library = $state<LibraryId | null>(seen?.library ?? null);
  let scope = $state(seen?.scope ?? ""),
    life = $state(seen?.life ?? "all"),
    use = $state(seen?.use ?? "all"),
    tag = $state(seen?.tag ?? ""),
    typed = $state(seen?.text ?? carried),
    text = $state(seen?.text ?? carried.trim());
  let tags = $state.raw<string[]>(seen?.tags ?? []),
    items = $state.raw<IdeaSummary[]>(seen?.items ?? []),
    next = $state.raw<IdeaCursor | null>(seen?.next ?? null);
  let total = $state(seen?.total ?? 0),
    loading = $state(seen === null),
    updating = $state(seen?.updating ?? false);
  let shownKey = $state(seen?.shownKey ?? "");
  // Kho còn ý ở Lưu trữ: chưa phải «trống lần đầu», bộ lọc phải còn để tới được các ý đó.
  let anyArchived = $state(seen?.anyArchived ?? false);
  const changes = new IdeaChanges(api);
  // «Viết từ ý này» đang tạo bản thảo.
  let drafting = $state(false);
  const busy = $derived(changes.busy || drafting);
  let editor = $state.raw<IdeaEditor>(),
    available = $state.raw<IdeaTag[]>([]),
    review = $state(false),
    quick = $state(false),
    places = $state.raw<IdeaUseItem[]>([]),
    managing = $state(false);
  let captureDialog = $state<{ show(scope: string): Promise<void> }>(),
    naming = $state(false);
  let bodyField = $state<HTMLTextAreaElement>();
  // Ý vừa đóng vì đang rời trang.
  let leftOpen = $state<string | null>(null);
  // Lần đóng cửa sổ trước đã phải ở lại vì trang này. Hết phần chưa lưu ở cả ý đang mở lẫn hộp «Ghi ý» thì quên, để
  // lần lỗi sau lại ở lại trước như lần đầu (phiếu P-F20, hàng 7).
  let refused = false;
  $effect(() => {
    const { text: words, unlinked } = desk.capture;
    if (!editor?.dirty && words.trim() === "" && unlinked.length === 0)
      refused = false;
  });
  let searching = false,
    delay: ReturnType<typeof globalThis.setTimeout>,
    recheck: ReturnType<typeof globalThis.setTimeout>,
    generation = 0,
    selection = 0;
  const INDEX_RECHECK_MS = 1000;
  // Lỗi đọc danh sách và nơi chứa: báo ở đầu danh sách. Lỗi của một ý báo trong cột.
  type ReadFailure = {
    readonly part: "init" | "list";
    readonly error: unknown;
    readonly retry: () => void;
  };
  let failures = $state.raw<readonly ReadFailure[]>([]);
  // Ý vừa bấm mà chưa mở được, hoặc ý đang mở mà chưa đọc lại được.
  type ReadIssue = {
    readonly title: string;
    readonly problem: string;
    readonly retry: () => void;
  };
  let unread = $state.raw<ReadIssue>();
  let heading = $state<HTMLElement>(),
    tagsHeading = $state<HTMLElement>(),
    lifeField = $state<HTMLElement>(),
    archiveField = $state<HTMLElement>();
  const archived = $derived(life === "archived");
  const choices = $derived([
    ...(library
      ? [{ value: library as string, label: t("ideas.live.library") }]
      : []),
    ...stories.map((s) => ({ value: s.story_id, label: s.title })),
  ]);
  const lifecycle = LIFECYCLE_FILTERS.map((value) => ({
    value,
    label: t(
      value === "all"
        ? "ideas.filter.lifecycle.all"
        : "ideas.lifecycle." + value,
    ),
  }));
  const uses = USE_FILTERS.map((value) => ({
    value,
    label: t(value === "all" ? "ideas.filter.use.all" : "ideas.use." + value),
  }));
  // Ô tên không theo `busy`: đang đặt tên mà một lượt ghi khác chạy thì ô không được biến mất.
  const editable = $derived(
    !readonly &&
      quick &&
      !!editor?.data.idea.revision_id &&
      !editor.data.idea.archived,
  );
  const writable = $derived(editable && !busy);
  const filterKey = $derived(
    JSON.stringify([scope, life, use, tag, archived ? "" : text]),
  );
  // Các hàng đang hiện thuộc bộ lọc trước: còn thấy, mờ, không bấm được.
  const stale = $derived(listed && shownKey !== filterKey);
  const unfiltered = $derived(
    !scope && !tag && life === "all" && use === "all" && !text,
  );
  const first = $derived(
    listed &&
      !stale &&
      !items.length &&
      !updating &&
      unfiltered &&
      !anyArchived &&
      !failures.length,
  );
  // Vì sao ý đang mở chỉ xem được; cùng những câu ở đầu cột chi tiết.
  const blocked = $derived.by(() => {
    if (readonly) return t("loi.vault.read_only");
    if (editor?.data.idea.archived) return t("ideas.detail.archived");
    if (!quick) return t("loi.module.off");
    return editor?.data.idea.revision_id ? "" : t("ideas.live.legacy");
  });
  let usesPanel = $state<{ pick(mode: "share" | "copy"): void }>();
  let draft = $state<{ start(): Promise<void> }>();
  // Nơi nhận bản thảo đang tắt Ý tưởng.
  let draftRefusal = $state("");
  const ideaCommands = $derived.by(() => {
    const own = editor?.data.idea.scope_id === library;
    const reason = (text: string) => (text ? { detail: text } : {});
    return [
      {
        id: "draft",
        label: t("ideas.draft.open"),
        disabled: !writable || draftRefusal !== "",
        ...reason(blocked || draftRefusal),
      },
      // Kho chưa có Truyện: không có nơi nhận thì không có lệnh, như hàng nút cuối cột (phiếu P-F45, hàng 9i).
      ...(choices.length > 1
        ? [
            {
              id: "copy",
              label: t("ideas.copy.open"),
              disabled: !writable,
              ...reason(blocked),
            },
          ]
        : []),
      ...(own && stories.length
        ? [
            {
              id: "share",
              label: t("ideas.share.open"),
              disabled: !writable,
              ...reason(blocked),
            },
          ]
        : []),
    ];
  });
  function runIdeaCommand(id: string) {
    if (id === "draft") void draft?.start();
    else usesPanel?.pick(id === "copy" ? "copy" : "share");
  }
  function failure(
    part: ReadFailure["part"],
    error: unknown,
    retry: () => void,
  ) {
    noteOff(api, error);
    clearFailure(part);
    failures = [...failures, { part, error, retry }];
  }
  function clearFailure(part: ReadFailure["part"]) {
    failures = failures.filter((f) => f.part !== part);
  }
  // Trang đã gỡ: lượt ghi còn dở vẫn báo kết quả, nhưng không còn chỗ đặt focus.
  let gone = false;
  const focusLost = () => {
    const { activeElement, body } = globalThis.document;
    return !gone && (activeElement === null || activeElement === body);
  };
  const rowButton = (id: string) =>
    root.querySelector<HTMLElement>(
      `[data-idea-id="${CSS.escape(id)}"] button`,
    );
  // Ô tìm là chỗ quay về khi hàng không còn; ở Lưu trữ ô tìm tắt thì về ô chọn đầu tiên, lúc trống lần đầu về «Ghi ý».
  function focusTools() {
    const main = root.querySelector("[data-ideas-main]");
    (
      main?.querySelector<HTMLElement>("[data-search] input:enabled") ??
      main?.querySelector<HTMLElement>("[data-tools] button:enabled") ??
      main?.querySelector<HTMLElement>("button:enabled")
    )?.focus();
  }
  // Ý vừa rời danh sách ở hàng `index`: về hàng kế, hết hàng sau thì hàng cuối.
  function focusRowAt(index: number) {
    if (gone) return;
    const rows = root.querySelectorAll<HTMLElement>("[data-idea-id] button");
    const next = index < 0 ? undefined : rows[Math.min(index, rows.length - 1)];
    if (next) next.focus();
    else focusTools();
  }
  // Lượt đầu chưa lọc theo phạm vi nên hai lượt đọc không đợi nhau.
  async function init() {
    clearFailure("init");
    const list = load(undefined, items.length, listed);
    try {
      const scopes = await readScopes(api);
      settleScopes(() => ({ library, stories } = scopes));
    } catch (error) {
      settleScopes(() => failure("init", error, () => void init()));
    }
    await list;
  }
  // `quiet`: đọc lại ngầm khi bản lần trước đang hiện, sau một lượt ghi, hay khi chỉ mục đang cập nhật, nên không đổi
  // màn sang trạng thái đang tải. Hai việc đó dùng chung lượt đọc và số lượt này: lượt mới bỏ lượt cũ cùng hẹn đọc lại của nó.
  async function load(cursor?: IdeaCursor, keep = 0, quiet = false) {
    clearFailure("list");
    globalThis.clearTimeout(recheck);
    const current = ++generation;
    loading = !quiet;
    const key = filterKey;
    const plain = unfiltered;
    try {
      const request = {
        scope_id: scope || undefined,
        archived,
        limit: DEFAULT_PAGE_SIZE,

        lifecycle_code: archived || life === "all" ? undefined : life,
        use_code: use === "all" ? undefined : use,
        tag_name: tag || undefined,
        text: archived ? undefined : text || undefined,
      };
      const res = await api.ideaList({ ...request, cursor });
      if (current !== generation) return;
      // Sau tự lưu, đọc lại đủ các trang đã mở theo con trỏ mới.
      while (res.next && res.items.length < keep) {
        const page = await api.ideaList({ ...request, cursor: res.next });
        if (current !== generation) return;
        res.items.push(...page.items);
        res.next = page.next;
      }
      const old =
        !cursor && plain && !res.items.length && !res.index_updating
          ? await hasArchived()
          : false;
      if (current !== generation) return;
      settleList(() => {
        if (current !== generation) return;
        if (plain) anyArchived = old;
        if (!cursor) {
          tags = res.tag_names ?? [];
          total = res.total ?? 0;
        }
        items = cursor ? [...items, ...res.items] : res.items;
        next = res.next;
        listed = true;
        shownKey = key;
        loading = false;
        updating = res.index_updating;
        if (updating)
          recheck = globalThis.setTimeout(
            () => void load(undefined, items.length, true),
            INDEX_RECHECK_MS,
          );
      });
    } catch (error) {
      settleList(() => {
        if (current !== generation) return;
        failure("list", error, () => void load(cursor, keep));
        loading = false;
        updating = false;
      });
    }
  }
  // Đọc lỗi thì coi như có, để không giấu bộ lọc nhầm.
  async function hasArchived(): Promise<boolean> {
    try {
      return (
        (await api.ideaList({ archived: true, limit: 1 })).items.length > 0
      );
    } catch {
      return true;
    }
  }
  function search(value: string) {
    typed = value;
    globalThis.clearTimeout(delay);
    if (searching) return;
    delay = globalThis.setTimeout(() => {
      text = typed.trim();
      void load();
    }, 200);
  }
  async function open(id: string, discard = false): Promise<void> {
    const current = ++selection;
    if (!discard && editor && !(await editor.flush())) return;
    if (current !== selection) return;
    try {
      const data = await api.ideaGet({ idea_id: id });
      const around = await readAround(data.idea.id, data.idea.scope_id);
      if (current !== selection) return;
      // Tác giả vẫn gõ được trong lúc chờ đọc ý kế tiếp. Chỉ thay cột sau
      // khi cả phần gõ thêm đã được ghi lên đúng ý cũ.
      if (!discard && editor) {
        if (!(await editor.flush()) || current !== selection) return;
        if (
          editor.data.idea.id === id &&
          editor.data.idea.revision_id !== data.idea.revision_id
        ) {
          return open(id, true);
        }
      }
      showAround(around);
      leftOpen = null;
      unread = undefined;
      editor = editorOf(data);
      await tick();
      heading?.focus();
    } catch (error) {
      if (current !== selection) return;
      noteOff(api, error);
      const name = items.find((row) => row.id === id)?.display_title;
      unread = {
        title: name
          ? t("ideas.live.open_failed", { title: name })
          : t("ideas.live.open_failed_plain"),
        problem: message(error),
        retry: () => void open(id, discard),
      };
    }
  }
  const editorOf = (data: IdeaGetRes) =>
    new IdeaEditor(api, data, () => void load(undefined, items.length, true));
  // Ý đang mở lúc rời trang: mở lại mà không lấy focus. Ý không còn hay đọc lỗi thì chỉ còn danh sách.
  async function reopen(id: string) {
    const current = ++selection;
    try {
      const data = await api.ideaGet({ idea_id: id });
      const around = await readAround(data.idea.id, data.idea.scope_id);
      settleDetail(() => {
        if (current !== selection || editor) return;
        showAround(around);
        editor = editorOf(data);
      });
    } catch {
      settleDetail();
    }
  }
  $effect(() => {
    if (!listed) return;
    memory.data = {
      library,
      stories,
      scope,
      life,
      use,
      tag,
      text,
      tags,
      items,
      next,
      total,
      updating,
      shownKey,
      anyArchived,
      openId: editor?.data.idea.id ?? leftOpen,
    };
  });
  // Tính năng, tag của phạm vi và nơi dùng hiện quanh nội dung ý.
  async function readAround(idea_id: string, scope_id: string) {
    const target = stories.find((s) => s.story_id === scope_id);
    const [flags, { tags }, { uses }] = await Promise.all([
      target || scope_id === library
        ? api.features.read(
            target
              ? { kind: "story", id: target.story_id }
              : { kind: "library", id: library! },
            ["idea.quick", "idea.review"],
          )
        : null,
      api.ideaTagList({ scope_id }),
      api.ideaUseList({ idea_id }),
    ]);
    return { flags, tags, uses };
  }
  function showAround(around: Awaited<ReturnType<typeof readAround>>) {
    review = !!around.flags?.["idea.review"];
    quick = !!around.flags?.["idea.quick"];
    available = around.tags;
    places = around.uses;
  }
  // Đọc lại ý đang mở và danh sách sau khi ghi nơi dùng hoặc tag, giữ nguyên chữ đang gõ và focus.
  async function reload(id?: string) {
    const current = editor;
    const { idea } = current?.data ?? {};
    if (current && idea && (id === undefined || idea.id === id)) {
      try {
        const [fresh, around] = await Promise.all([
          api.ideaGet({ idea_id: idea.id }),
          readAround(idea.id, idea.scope_id),
        ]);
        if (editor === current) {
          current.adopt(fresh, idea.revision_id);
          showAround(around);
          unread = undefined;
        }
      } catch (error) {
        if (editor === current) {
          noteOff(api, error);
          unread = {
            title: t("ideas.live.reload_failed"),
            problem: message(error),
            retry: () => void reload(idea.id),
          };
        }
      }
    }
    await load(undefined, items.length, true);
  }
  async function close() {
    const old = editor;
    if (!old || !(await old.flush())) return;
    selection++;
    leftOpen = null;
    unread = undefined;
    editor = undefined;
    await tick();
    const row = rowButton(old.data.idea.id);
    if (row) row.focus();
    else focusTools();
  }
  // Cột chỉ có câu lỗi của ý chưa mở được.
  async function dismissUnread() {
    selection++;
    unread = undefined;
    await tick();
    if (focusLost()) focusTools();
  }
  async function showCapture() {
    if (editor && !(await editor.flush())) return;
    await captureDialog?.show(scope);
  }
  function captured({ ideaId, place }: Captured) {
    seenVersion = desk.version;
    life = use = "all";
    tag = typed = text = "";
    if (scope && place) scope = place.scope_id;
    void Promise.all([load(), open(ideaId)]);
  }
  // Phím ghi ý ở vỏ lấy sẵn phạm vi đang lọc.
  $effect(() => {
    desk.scope = scope;
    return () => {
      desk.scope = "";
    };
  });
  // Ý ghi bằng phím ở vỏ khi trang đang mở: đọc lại danh sách.
  let seenVersion = desk.version;
  $effect(() => {
    if (desk.version === seenVersion) return;
    seenVersion = desk.version;
    untrack(() => void load(undefined, items.length, true));
  });
  function typingField() {
    const { activeElement } = globalThis.document;
    return bodyField && bodyField === activeElement ? bodyField : null;
  }
  // Trước khi lấy chữ của ý sang nơi khác (P-F38): chốt cả từ đang ghép rồi lưu. Không lưu được thì ở lại, câu lỗi hiện
  // dưới ô nội dung như mọi lượt lưu.
  const settleText = () =>
    editor?.settle(typingField() ?? undefined) ?? Promise.resolve(true);
  // Cổng lưu chung khi đổi màn, đổi kho, đóng cửa sổ (P-E60): lưu ý đang mở. Chữ ở hộp «Ghi ý» có cổng riêng (P-F11).
  async function drain(closing: boolean): Promise<SaveOutcome> {
    const field = typingField();
    const edited = editor ? editor.settle(field ?? undefined) : true;
    field?.blur();
    if (await edited) return "done";
    // Ở lại: trả focus về ô đang gõ khi chưa nơi nào nhận.
    await tick();
    if (globalThis.document.activeElement === globalThis.document.body)
      field?.focus();
    if (closing && refused) return "ask";
    if (closing) refused = true;
    return "blocked";
  }
  async function change(next: Change) {
    if (busy || readonly) return;
    const { ideaId } = next;
    const outcome = await changes.run(
      next,
      async () => editor?.data.idea.id !== ideaId || (await editor.flush()),
    );
    await tick();
    if (outcome === "done") next.done?.();
    // Nút vừa bấm đã mất hay đã mờ giữa chừng: focus ở lại nhóm điều khiển đó.
    if (focusLost())
      ({
        life: lifeField?.querySelector("button"),
        tags: tagsHeading,
        archive: archiveField?.querySelector("button"),
      })[next.kind]?.focus();
    if (outcome !== "uncertain") return;
    // Lõi có thể đã ghi: đọc lại để ô hiện đúng giá trị trong kho; đã đúng thì không còn gì để thử lại.
    await reload(ideaId);
    const idea = editor?.data.idea;
    if (idea?.id === ideaId && next.reached?.(idea))
      changes.forget(ideaId, next.kind);
  }
  function setLife(ideaId: string, lifecycle_code: string) {
    const op_id = newOpId();
    void change({
      ideaId,
      kind: "life",
      failedKey: "ideas.live.life_failed",
      lifecycle: lifecycle_code,
      reached: (idea) => idea.lifecycle_code === lifecycle_code,
      send: () =>
        api.ideaLifecycleSet({ op_id, idea_id: ideaId, lifecycle_code }),
      settle: () => reload(ideaId),
    });
  }
  // Nút vừa bấm mất theo thẻ của nó, nên focus về tiêu đề «Tag» ngay.
  function changeTags(ideaId: string, send: () => Promise<unknown>) {
    tagsHeading?.focus();
    void change({
      ideaId,
      kind: "tags",
      failedKey: "ideas.live.tags_failed",
      send,
      settle: () => reload(ideaId),
    });
  }
  function link(idea_id: string, tag_id: string, linked: boolean) {
    const op_id = newOpId();
    changeTags(idea_id, () =>
      api.ideaTagLink({ op_id, idea_id, tag_id, linked }),
    );
  }
  function addTag(name: string): undefined {
    if (!editor) return;
    const { id: idea_id, scope_id } = editor.data.idea;
    const op_id = newOpId(),
      linkId = newOpId();
    changeTags(idea_id, async () => {
      const { tag } = await api.ideaTagCreate({ op_id, scope_id, name });
      await api.ideaTagLink({
        idea_id,
        op_id: linkId,
        tag_id: tag.id,
        linked: true,
      });
    });
  }
  // Lưu trữ và khôi phục đều đưa ý ra khỏi danh sách đang xem: đóng cột, focus về hàng kế rồi mới báo, vì `Toast` nhớ
  // phần tử đang có focus.
  function leaveList(
    ideaId: string,
    archived: boolean,
    failedKey: string,
    send: () => Promise<unknown>,
    report: () => void,
  ) {
    const index = items.findIndex(({ id }) => id === ideaId);
    void change({
      ideaId,
      kind: "archive",
      failedKey,
      reached: (idea) => idea.archived === archived,
      send,
      settle: () => {
        if (editor?.data.idea.id === ideaId) editor = undefined;
        return load(undefined, items.length, true);
      },
      done: () => {
        focusRowAt(index);
        report();
      },
    });
  }
  function restore(idea_id: string) {
    const op_id = newOpId();
    leaveList(
      idea_id,
      false,
      "ideas.live.restore_failed",
      () => api.ideaRestore({ idea_id, op_id }),
      () => showToast({ message: t("ideas.live.restored") }),
    );
  }
  function archive(idea_id: string) {
    const op_id = newOpId();
    leaveList(
      idea_id,
      true,
      "ideas.live.archive_failed",
      () => api.ideaArchive({ idea_id, op_id }),
      () =>
        showToast({
          message: t("ideas.live.archived"),
          onundo: undoArchive(idea_id),
        }),
    );
  }
  // Hoàn tác từ thông báo: ý không mở trong cột, nên lỗi báo bằng thông báo kèm Hoàn tác để gửi lại đúng lượt đó.
  function undoArchive(idea_id: string): () => void {
    const op_id = newOpId();
    const undo = async (): Promise<void> => {
      try {
        await answered(api.ideaRestore({ idea_id, op_id }));
      } catch (error) {
        noteOff(api, error);
        showToast({ message: message(error), onundo: () => void undo() });
        return;
      }
      changes.forget(idea_id);
      await reload(idea_id);
      await tick();
      if (focusLost()) {
        const row = rowButton(idea_id);
        if (row) row.focus();
        else focusTools();
      }
      showToast({ message: t("ideas.live.restored") });
    };
    return () => void undo();
  }
  onMount(() => {
    // `?id=`: mở thẳng một ý, từ «Mở ý đầy đủ» ở cột Ý tưởng (phiếu P-E29).
    const wanted = params.get("id");
    if (!wanted && seen?.openId) void reopen(seen.openId);
    else settleDetail();
    void init().then(() => {
      if (wanted && choices.length && !editor) void open(wanted);
    });
    embedded = !!root.closest('[role="tabpanel"]');
    const release = guardIdeas(
      root,
      () => !!editor?.dirty,
      async () => {
        if (
          editor &&
          !(await editor.flush()) &&
          globalThis.confirm(t("ideas.live.stay"))
        )
          return false;
        leftOpen = editor?.data.idea.id ?? null;
        editor = undefined;
        return true;
      },
    );
    const unregister = registerPendingSave(drain);
    return () => {
      globalThis.clearTimeout(delay);
      globalThis.clearTimeout(recheck);
      generation++;
      selection++;
      gone = true;
      unregister();
      release();
    };
  });
</script>

{#snippet dots()}
  <svg class="dots" viewBox="0 0 24 24" aria-hidden="true">
    <path d="M6 12h.01M12 12h.01M18 12h.01" />
  </svg>
{/snippet}
{#snippet captureButton()}
  <span title={readonly ? t("loi.vault.read_only") : undefined}>
    <Button
      label={t("ideas.list.capture")}
      variant="primary"
      disabled={readonly || busy || !choices.length}
      onclick={() => void showCapture()}
    />
  </span>
{/snippet}
{#snippet clearButton()}
  <Button
    label={t("ideas.no_match.clear")}
    onclick={() => {
      globalThis.clearTimeout(delay);
      scope = tag = typed = text = "";
      life = use = "all";
      void load();
      root.querySelector<HTMLElement>("[data-search] input")?.focus();
    }}
  />
{/snippet}
{#snippet indexing()}
  <p role="status">{t("ideas.live.updating")}</p>
{/snippet}
{#snippet head()}
  <div class="row head" aria-hidden="true">
    <span>{t("ideas.list.head_idea")}</span><span>
      {t("ideas.list.head_tag")}
    </span><span>{t("ideas.list.head_use")}</span>
  </div>
{/snippet}
{#snippet cross()}×{/snippet}
{#snippet changeProblem(ideaId: string, kind: ChangeKind)}
  {@const failed = changes.failureOf(ideaId, kind)}
  {#if failed}
    <ChangeProblem
      title={t(failed.change.failedKey)}
      problem={failed.problem}
      {busy}
      disabled={readonly || !quick}
      onretry={() => void change(failed.change)}
    />
  {/if}
{/snippet}
{#snippet unreadProblem({ title, problem, retry }: ReadIssue)}
  <ChangeProblem {title} {problem} disabled={busy} onretry={retry} />
{/snippet}
<div class="page" bind:this={root}>
  <div class="main" data-ideas-main>
    <!-- Ở tab của Thư viện thì trang Thư viện đã có dải này. -->
    {#if readonly && !embedded}<ViewStateNotice state="read_only" />{/if}
    {#each failures as { part, error, retry } (part)}
      <div>
        <ReadProblem
          {error}
          onretry={() => {
            // Nút biến mất cùng dải báo.
            clearFailure(part);
            focusTools();
            retry();
          }}
        />
        {#if !embedded && !choices.length}<Button
            label={t("library.move.back")}
            onclick={onback}
          />{/if}
      </div>
    {/each}
    {#if !first}
      <div class="tools" data-tools>
        <div
          class="search"
          data-search
          oncompositionstart={() => {
            searching = true;
            globalThis.clearTimeout(delay);
          }}
          oncompositionend={() => {
            searching = false;
            search(typed);
          }}
        >
          <TextField
            label={t("ideas.list.search")}
            value={typed}
            oninput={search}
            disabled={archived}
          />
          {#if archived}<small>{t("ideas.live.disabled")}</small>{/if}
        </div>
        <Dropdown
          label={t("ideas.filter.scope")}
          options={[{ value: "", label: t("ideas.live.all") }, ...choices]}
          value={scope}
          onchange={(v: string) => {
            scope = v;
            tag = "";
            void load();
          }}
        />
        <Dropdown
          label={t("ideas.filter.lifecycle")}
          options={lifecycle}
          value={life}
          onchange={(v: string) => {
            life = v;
            tag = "";
            void load();
          }}
        />
        <Dropdown
          label={t("ideas.filter.use")}
          options={uses}
          value={use}
          onchange={(v: string) => {
            use = v;
            void load();
          }}
        />
        <Dropdown
          label={t("ideas.filter.tag")}
          options={[
            { value: "", label: t("ideas.filter.tag.all") },
            ...tags.map((value) => ({ value, label: value })),
          ]}
          value={tag}
          onchange={(v: string) => {
            tag = v;
            void load();
          }}
        />
        <span class="end">
          {@render captureButton()}
          <MenuButton
            label={t("ideas.list.menu")}
            items={[
              {
                id: "tags",
                label: t("ideas.list.manage_tags"),
                disabled: !choices.length,
              },
            ]}
            onselect={() => (managing = true)}
          >
            {@render dots()}
          </MenuButton>
        </span>
      </div>
    {/if}
    {#if !listed && !failures.length}
      {@render head()}
      <div
        class="waiting"
        role="status"
        aria-busy="true"
        aria-label={t("ideas.live.loading")}
      >
        <span></span><span></span><span></span><span></span>
      </div>
    {:else if items.length}
      <div
        class="list"
        class:stale
        inert={stale}
        aria-busy={stale && loading}
        data-idea-list
      >
        <div class="table">
          {@render head()}
          <ul aria-label={t("ideas.list.label")}>
            {#each items as row (row.id)}
              {@const { title, rest } = summaryLines(row)}
              <li
                class="row"
                class:current={row.id === editor?.data.idea.id}
                data-idea-id={row.id}
                aria-label={title}
              >
                <span class="name">
                  <b>{title}</b>{#if rest}<small>{rest}</small>{/if}
                </span>
                <span>
                  {[
                    ...row.tags.map((x) => x.name),
                    row.source === "shared"
                      ? t("ideas.share.label")
                      : row.story_title === null
                        ? t("ideas.live.library")
                        : storyName(row.story_title),
                  ].join(" · ")}
                </span>
                <span>
                  {t(
                    "ideas.lifecycle." +
                      (archived ? "archived" : row.lifecycle_code),
                  )} · {useSummaryLine(row.use_summary)}
                </span>
                <span class="open">
                  <Button
                    label={t("ideas.list.open")}
                    disabled={busy}
                    onclick={() => void open(row.id)}
                  />
                </span>
              </li>
            {/each}
          </ul>
        </div>
        <div>
          {t("ideas.live.count", { count: total })}
          {#if next}<Button
              label={t("ideas.live.more")}
              disabled={loading}
              onclick={() => {
                if (next) void load(next);
              }}
            />{/if}
        </div>
      </div>
      <!-- Dưới danh sách, để lượt đọc lại không đẩy các hàng đang hiện (phiếu P-E79). -->
      {#if updating && !stale}{@render indexing()}{/if}
    {:else if updating && !stale}
      {@render indexing()}
    {:else if listed && !failures.length}
      {#if first}
        <EmptyState
          title={t("ideas.first.title")}
          description={t("ideas.first.description")}
          actions={captureButton}
        />
      {:else if unfiltered && !stale}
        <!-- Mọi ý đều ở Lưu trữ: bộ lọc và «Ghi ý» vẫn ở trên. -->
        <EmptyState
          title={t("ideas.first.title")}
          description={t("ideas.first.description")}
        />
      {:else}
        <!-- Lần đọc trước cũng không có hàng nào, nên đang đọc thì giữ nguyên câu, mờ đi. -->
        <div class:stale inert={stale} aria-busy={stale}>
          <EmptyState
            title={t("ideas.no_match.title")}
            description={t("ideas.no_match.description")}
            actions={clearButton}
          />
        </div>
      {/if}
    {/if}
  </div>
  {#if editor}
    {@const edit = editor}
    {@const idea = edit.data.idea}
    {@const free = available.filter(
      (x) => !edit.data.tags.some((tag) => tag.id === x.id),
    )}
    <aside data-idea-detail aria-label={t("ideas.detail.label")}>
      {#if unread}{@render unreadProblem(unread)}{/if}
      <div class="detail-head">
        <div class="title">
          <div
            role="heading"
            aria-level="2"
            tabindex="-1"
            bind:this={heading}
            data-idea-name
          >
            {#key idea.id}
              <EditableTitle
                size="heading"
                tag="p"
                value={idea.title}
                untitled={ideaLines(idea).title}
                readOnly={!editable}
                onsave={(opId: OpId, title: string) => edit.rename(opId, title)}
              />
            {/key}
          </div>
          <small>
            {choices.find((c) => c.value === idea.scope_id)?.label} · {t(
              "ideas.lifecycle." +
                (idea.archived ? "archived" : idea.lifecycle_code),
            )}
          </small>
          {#if edit.data.copied_from}
            <small data-idea-origin>
              {edit.data.copied_from.title
                ? t("ideas.copy.from", { title: edit.data.copied_from.title })
                : t("ideas.copy.from_missing")}
            </small>
          {/if}
        </div>
        <span class="end">
          <MenuButton
            label={t("ideas.detail.menu")}
            items={ideaCommands}
            onselect={runIdeaCommand}
          >
            {@render dots()}
          </MenuButton>
          <Button
            iconOnly
            icon={cross}
            label={t("ideas.detail.close")}
            disabled={busy}
            onclick={() => void close()}
          />
        </span>
      </div>
      {#if idea.archived}<p>{t("ideas.detail.archived")}</p>{/if}
      {#if !quick}<p>
          {t("ideas.off.title")}
          {t("ideas.off.description")}
        </p>{/if}
      {#if !idea.revision_id}<p>{t("ideas.live.legacy")}</p>{/if}
      <label>
        {t("ideas.detail.body")}
        <textarea
          class="body"
          rows="5"
          bind:this={bodyField}
          readonly={readonly || idea.archived || !idea.revision_id || busy}
          value={edit.text}
          oncompositionstart={() => edit.begin()}
          oncompositionend={(e) => edit.finish(e.currentTarget.value)}
          oninput={(e) => edit.input(e.currentTarget.value)}
          onblur={() => void edit.flush()}></textarea>
      </label>
      {#if edit.error}<div role="alert">
          {edit.error}
          {#if edit.conflict}<Button
              label={t("ideas.live.latest")}
              onclick={() => void open(idea.id, true)}
            />
          {:else}<Button
              label={t("ideas.live.retry")}
              onclick={() => void edit.flush(true)}
            />{/if}
        </div>{/if}
      {#key idea.id}
        <IdeaDraft
          bind:this={draft}
          {idea}
          title={ideaLines(idea).title}
          usedIn={edit.data.used_in}
          filter={scope}
          {library}
          {writable}
          bind:refusal={draftRefusal}
          bind:busy={drafting}
          settle={settleText}
        />
      {/key}
      <!-- Khối bọc giữ ô cao 32 px khi cột phải cuộn (phiếu P-F45, hàng 9e). -->
      <div class="group" bind:this={lifeField} data-idea-life>
        <Dropdown
          label={t("ideas.filter.lifecycle")}
          options={lifecycle.slice(1, -1)}
          value={changes.lifecycleOf(idea.id) ?? idea.lifecycle_code}
          controlled
          disabled={!review || !writable}
          onchange={(v: string) => setLife(idea.id, v)}
        />
        {@render changeProblem(idea.id, "life")}
      </div>
      {#if !review}<small>{t("ideas.live.review")}</small>{/if}
      <TagChips
        tags={edit.data.tags}
        {writable}
        bind:heading={tagsHeading}
        onremove={(tagId: string) => link(idea.id, tagId, false)}
      />
      {#if writable}
        <div>
          <MenuButton
            label={t("ideas.detail.add_tag")}
            items={[
              ...free.map((x) => ({ id: x.id, label: x.name })),
              { id: "new", label: t("ideas.detail.new_tag") },
            ]}
            onselect={(id: string) => {
              if (id === "new") naming = true;
              else link(idea.id, id, true);
            }}
          />
        </div>
      {/if}
      {@render changeProblem(idea.id, "tags")}
      {#key idea.id}
        <VaultUses
          bind:this={usesPanel}
          {idea}
          title={ideaLines(idea).title}
          items={places}
          usedIn={edit.data.used_in}
          stories={idea.scope_id === library
            ? stories.map((s) => ({ id: s.story_id, label: s.title }))
            : [
                {
                  id: idea.scope_id,
                  label:
                    choices.find((c) => c.value === idea.scope_id)?.label ?? "",
                },
              ]}
          copyPlaces={choices
            .filter((c) => c.value !== idea.scope_id)
            .map((c) => ({ id: c.value, label: c.label }))}
          {library}
          {writable}
          settle={settleText}
          {reload}
        />
      {/key}
      <div class="group" bind:this={archiveField}>
        {@render changeProblem(idea.id, "archive")}
        {#if idea.archived}<Button
            label={t("ideas.live.restore")}
            disabled={readonly || !quick || busy || !idea.revision_id}
            onclick={() => restore(idea.id)}
          />
        {:else}<Button
            label={t("ideas.live.archive")}
            disabled={!writable}
            onclick={() => archive(idea.id)}
          />{/if}
      </div>
    </aside>
    <TagNameDialog
      bind:open={naming}
      title={t("ideas.tag_name.create_title", {
        scope: choices.find((c) => c.value === idea.scope_id)?.label ?? "",
      })}
      submitLabel={t("ideas.tag_name.create")}
      onsubmit={addTag}
    />
  {:else if unread}
    <aside data-idea-detail aria-label={t("ideas.detail.label")}>
      <div class="detail-head">
        <div class="title">{@render unreadProblem(unread)}</div>
        <Button
          iconOnly
          icon={cross}
          label={t("ideas.detail.close")}
          onclick={() => void dismissUnread()}
        />
      </div>
    </aside>
  {/if}
</div>
<VaultTagManager
  bind:open={managing}
  scopes={choices.map((c) => ({ id: c.value, label: c.label }))}
  {library}
  initial={scope}
  onchanged={async (previous?: string, next?: string) => {
    // Đang lọc theo đúng tag vừa đổi thì bộ lọc đi theo tên mới, hoặc bỏ lọc.
    if (previous !== undefined && previous === tag) tag = next ?? "";
    await reload();
  }}
/>
<CaptureDialog bind:this={captureDialog} onsaved={captured} />

<style>
  .page {
    display: flex;
    align-items: flex-start;
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text);
  }

  .main {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-4);
    min-inline-size: 0;
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-2);
  }

  .search {
    flex: 1;
    min-inline-size: calc(var(--space-8) * 2);
  }

  .end {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-inline-start: auto;
  }

  .dots {
    display: block;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-width: 2.4;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Bốn cột của `.tr4.i` ở A26. */
  .row {
    display: grid;
    grid-template-columns:
      minmax(0, 1.7fr) minmax(0, 1fr) minmax(0, 1fr)
      calc(var(--space-7) + var(--space-6));
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--space-7) + var(--space-1));
    box-sizing: border-box;
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .head {
    min-block-size: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .current {
    background: var(--color-selected);
  }

  .name {
    min-inline-size: 0;
  }

  .name b,
  .name small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name b {
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  .name small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .open {
    display: flex;
    justify-content: flex-end;
  }

  aside {
    position: sticky;
    inset-block-start: var(--space-2);
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-3);
    box-sizing: border-box;
    inline-size: calc(var(--space-8) * 5);
    max-block-size: calc(100vh - var(--frame-height) - var(--space-4));
    padding: var(--space-4) var(--space-3);
    overflow-y: auto;
    border-inline-start: var(--border-width) solid var(--color-line);
    background: var(--color-bg);
    overflow-wrap: anywhere;
  }

  /* Cột cuộn chứ không ép các khối con thấp lại. */
  aside > :global(*) {
    flex-shrink: 0;
  }

  .detail-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .title {
    flex: 1;
    min-inline-size: 0;
  }

  .title small {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  [data-idea-name] {
    font-weight: var(--font-weight-strong);
  }

  /* Ý không tên lấy cả dòng đầu làm tên: cắt ở hai dòng. */
  [data-idea-name] :global(.name) {
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .group {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .stale {
    opacity: 0.5;
  }

  .waiting {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .waiting span {
    block-size: var(--space-7);
    border-radius: var(--radius-control);
    background: var(--color-selected);
  }

  textarea {
    display: block;
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2);
    font: inherit;
    color: inherit;
    background: var(--color-paper);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    resize: vertical;
  }

  /* Nội dung ý tưởng là vùng viết: cùng phông, cỡ với trang giấy (P-E57). */
  textarea.body {
    font-family: var(--editor-font);
    font-size: var(--editor-font-size);
    line-height: var(--editor-line-height);
  }
</style>
