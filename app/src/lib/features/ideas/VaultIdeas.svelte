<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { IdeaGetRes } from "../../types/gen/IdeaGetRes";
  import type { IdeaSummary } from "../../types/gen/IdeaSummary";
  import type { IdeaCursor } from "../../types/gen/IdeaCursor";
  import type { IdeaTag } from "../../types/gen/IdeaTag";
  import type { IdeaUseItem } from "../../types/gen/IdeaUseItem";
  import type { Story } from "../../types/gen/Story";
  import type { LibraryId } from "../../types/gen/LibraryId";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { DEFAULT_PAGE_SIZE, LIFECYCLE_FILTERS, USE_FILTERS } from "./ideas";
  import CaptureDialog from "./CaptureDialog.svelte";
  import { captureDesk, readScopes } from "./capture-desk.svelte";
  import IdeaDraft from "./IdeaDraft.svelte";
  import { IdeaEditor, message } from "./idea-editor.svelte";
  import { useSummaryLine } from "./labels";
  import TagNameDialog from "./TagNameDialog.svelte";
  import VaultTagManager from "./VaultTagManager.svelte";
  import VaultUses from "./VaultUses.svelte";

  import type { FeatureViewProps } from "../../shell/registry";
  import {
    registerPendingSave,
    type SaveOutcome,
  } from "../../workspace/pending-saves";
  import { readSceneIdeaParams } from "../../workspace/scene-ideas.svelte";
  import type { Captured } from "../../workspace/idea-capture.svelte";
  import { guardIdeas } from "./leave";
  import { paintPart } from "../../shell/first-paint.svelte";
  import { remembered } from "../../shell/session-memory";
  let root: HTMLDivElement;
  let embedded = $state(false);
  let { params, onback }: FeatureViewProps = $props();
  const api = appCommands();
  const desk = captureDesk(api);
  const readonly = $derived(api.readOnly());
  // `?q=`: câu mang theo từ «Tìm trong Ý tưởng» ở Tìm kiếm (phiếu P-F43). `?scene=`: cảnh vừa bấm «2 ý để dành» ở
  // Timeline (phiếu P-K39). Dùng xong thì bỏ khỏi địa chỉ như bên Wiki, để quay lại trang không gặp lại bộ lọc tác giả
  // đã đổi.
  function takeFilter() {
    const query = params.get("q");
    const scene = readSceneIdeaParams(params);
    if (query === null && scene === null) return { query: "", scene };
    for (const name of ["q", "scene", "name", "story"]) params.delete(name);
    const rest = params.toString();
    const [place] = globalThis.location.hash.split("?");
    globalThis.history.replaceState(
      globalThis.history.state,
      "",
      rest ? `${place}?${rest}` : place,
    );
    return { query: query ?? "", scene };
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
    readonly openId: string | null;
    readonly scene: ReturnType<typeof readSceneIdeaParams>;
  }
  const memory = remembered<Seen>(api, "ideas.list");
  // Có câu hay cảnh mang theo thì bắt đầu từ đó, không lấy bộ lọc lần trước.
  const { query: carried, scene: asked } = untrack(takeFilter);
  const seen = carried === "" && asked === null ? memory.data : null;
  const settleScopes = paintPart();
  const settleList = paintPart(seen !== null);
  const settleDetail = paintPart();
  let listed = $state(seen !== null);
  let stories = $state.raw<Story[]>(seen?.stories ?? []),
    library = $state<LibraryId | null>(seen?.library ?? null);
  let scene = $state.raw(seen?.scene ?? asked);
  let scope = $state<string>(seen?.scope ?? asked?.story_id ?? ""),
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
    updating = $state(seen?.updating ?? false),
    busy = $state(false);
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
  type Failure = { target: string; problem: string; retry: () => void };
  let failures = $state.raw<Failure[]>([]);
  const locked = $derived(
    failures.some((f) => f.target === editor?.data.idea.id),
  );
  let heading = $state<HTMLElement>();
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
  const writable = $derived(
    !readonly &&
      quick &&
      !!editor?.data.idea.revision_id &&
      !editor.data.idea.archived &&
      !busy &&
      !locked,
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
      {
        id: "copy",
        label: t("ideas.copy.open"),
        disabled: !writable || choices.length < 2,
        ...reason(blocked),
      },
      ...(own
        ? [
            {
              id: "share",
              label: t("ideas.share.open"),
              disabled: !writable || !stories.length,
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
  function failure(error: unknown, again: () => void, target: string) {
    if (isAppError(error) && error.code === "module.off")
      api.features.invalidate();
    clearFailure(target);
    failures = [...failures, { target, problem: message(error), retry: again }];
  }
  function clearFailure(target: string) {
    failures = failures.filter((f) => f.target !== target);
  }
  // Lượt đầu chưa lọc theo phạm vi nên hai lượt đọc không đợi nhau.
  async function init() {
    clearFailure("init");
    const list = load(undefined, items.length, listed);
    try {
      const scopes = await readScopes(api);
      settleScopes(() => ({ library, stories } = scopes));
    } catch (error) {
      settleScopes(() => failure(error, () => void init(), "init"));
    }
    await list;
  }
  // `quiet`: đọc lại ngầm khi bản lần trước đang hiện hay khi chỉ mục đang cập nhật, nên không đổi màn sang trạng
  // thái đang tải. Hai việc đó dùng chung lượt đọc và số lượt này: lượt mới bỏ lượt cũ cùng hẹn đọc lại của nó.
  async function load(cursor?: IdeaCursor, keep = 0, quiet = false) {
    clearFailure("list");
    globalThis.clearTimeout(recheck);
    const current = ++generation;
    loading = !quiet;
    try {
      const request = {
        scope_id: scope || undefined,
        archived,
        limit: DEFAULT_PAGE_SIZE,

        lifecycle_code: archived || life === "all" ? undefined : life,
        target_id: scene?.scene_id,
        // Mọi nơi dùng của cảnh là các ý còn để dành, đúng số đã hiện ở Timeline.
        use_code: use !== "all" ? use : scene ? "unused" : undefined,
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
      settleList(() => {
        if (current !== generation) return;
        if (!cursor) {
          tags = res.tag_names ?? [];
          total = res.total ?? 0;
        }
        items = cursor ? [...items, ...res.items] : res.items;
        next = res.next;
        listed = true;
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
        failure(error, () => void load(cursor, keep), "list");
        loading = false;
        updating = false;
      });
    }
  }
  // Nút vừa bấm đi cùng dòng của cảnh: focus về ô tìm.
  function clearScene() {
    scene = null;
    void load();
    root.querySelector<HTMLElement>("[data-search] input")?.focus();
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
    clearFailure("open");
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
      editor = editorOf(data);
      await tick();
      heading?.focus();
    } catch (error) {
      if (current === selection)
        failure(error, () => void open(id, discard), "open");
    }
  }
  const editorOf = (data: IdeaGetRes) =>
    new IdeaEditor(api, data, () => void load(undefined, items.length));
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
      openId: editor?.data.idea.id ?? leftOpen,
      scene,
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
      clearFailure("open");
      try {
        const [fresh, around] = await Promise.all([
          api.ideaGet({ idea_id: idea.id }),
          readAround(idea.id, idea.scope_id),
        ]);
        if (editor === current) {
          current.adopt(fresh, idea.revision_id);
          showAround(around);
        }
      } catch (error) {
        if (editor === current)
          failure(error, () => void reload(idea.id), "open");
      }
    }
    await load(undefined, items.length);
  }
  async function close() {
    const old = editor;
    if (!old || !(await old.flush())) return;
    selection++;
    leftOpen = null;
    editor = undefined;
    await tick();
    globalThis.document
      .querySelector<HTMLElement>(
        '[data-idea-id="' + CSS.escape(old.data.idea.id) + '"] button',
      )
      ?.focus();
  }
  async function showCapture() {
    if (editor && !(await editor.flush())) return;
    await captureDialog?.show(scope);
  }
  function captured({ ideaId, place }: Captured) {
    seenVersion = desk.version;
    life = use = "all";
    tag = typed = text = "";
    scene = null;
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
    untrack(() => void load(undefined, items.length));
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
  async function change(
    id: string,
    action: () => Promise<unknown>,
    after?: () => void,
  ) {
    if (busy || readonly) return;
    busy = true;
    try {
      if (editor?.data.idea.id === id && !(await editor.flush())) return;
      await action();
      if (editor?.data.idea.id === id) {
        if (after) editor = undefined;
        else await open(id);
      }
      await load();
      after?.();
    } catch (error) {
      failure(error, () => void change(id, action, after), id);
    } finally {
      busy = false;
    }
  }
  function setLife(idea_id: string, lifecycle_code: string) {
    const op_id = newOpId();
    void change(idea_id, () =>
      api.ideaLifecycleSet({ op_id, idea_id, lifecycle_code }),
    );
  }
  function link(idea_id: string, tag_id: string, linked: boolean) {
    const op_id = newOpId();
    void change(idea_id, () =>
      api.ideaTagLink({ op_id, idea_id, tag_id, linked }),
    );
  }
  function addTag(name: string): undefined {
    if (!editor) return;
    const { id: idea_id, scope_id } = editor.data.idea;
    const op_id = newOpId(),
      linkId = newOpId();
    void change(idea_id, async () => {
      const { tag } = await api.ideaTagCreate({ op_id, scope_id, name });
      await api.ideaTagLink({
        idea_id,
        op_id: linkId,
        tag_id: tag.id,
        linked: true,
      });
    });
  }
  function restore(idea_id: string) {
    const op_id = newOpId();
    void change(
      idea_id,
      () => api.ideaRestore({ idea_id, op_id }),
      () => showToast({ message: t("ideas.live.restored") }),
    );
  }
  function archive(idea_id: string) {
    const op_id = newOpId();
    void change(
      idea_id,
      () => api.ideaArchive({ idea_id, op_id }),
      () =>
        showToast({
          message: t("ideas.live.archived"),
          onundo: () => restore(idea_id),
        }),
    );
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
      unregister();
      release();
    };
  });
</script>

{#snippet reading()}
  {#if loading}
    <LoadingState label={t("ideas.live.loading")} />
  {:else if updating}
    <p role="status">{t("ideas.live.updating")}</p>
  {/if}
{/snippet}

{#snippet dots()}
  <svg class="dots" viewBox="0 0 24 24" aria-hidden="true">
    <path d="M6 12h.01M12 12h.01M18 12h.01" />
  </svg>
{/snippet}
{#snippet captureButton()}
  <Button
    label={t("ideas.list.capture")}
    variant="primary"
    disabled={readonly || busy || !choices.length}
    onclick={() => void showCapture()}
  />
{/snippet}
{#snippet clearButton()}
  <Button
    label={t("ideas.no_match.clear")}
    onclick={() => {
      globalThis.clearTimeout(delay);
      scope = tag = typed = text = "";
      life = use = "all";
      scene = null;
      void load();
      root.querySelector<HTMLElement>("[data-search] input")?.focus();
    }}
  />
{/snippet}
<div class="page" bind:this={root}>
  <div class="main" data-ideas-main>
    {#each failures as issue (issue.target)}
      <div role="alert">
        {issue.problem}
        {#if !embedded && !choices.length}<Button
            label={t("library.move.back")}
            onclick={onback}
          />{/if}
        <Button
          label={t("ideas.live.retry")}
          disabled={busy}
          onclick={() => {
            clearFailure(issue.target);
            issue.retry();
          }}
        />
      </div>
    {/each}
    <div class="tools">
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
          // Cảnh thuộc nơi vừa rời.
          scene = null;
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
    {#if scene}
      <div class="scene" data-scene-filter>
        <span role="status">
          {scene.title
            ? t("ideas.filter.scene", { scene: scene.title })
            : t("ideas.filter.scene_untitled")}
        </span>
        <Button label={t("ideas.filter.scene_clear")} onclick={clearScene} />
      </div>
    {/if}
    {#if items.length}
      <div class="table">
        <div class="row head" aria-hidden="true">
          <span>{t("ideas.list.head_idea")}</span><span>
            {t("ideas.list.head_tag")}
          </span><span>{t("ideas.list.head_use")}</span>
        </div>
        <ul aria-label={t("ideas.list.label")}>
          {#each items as row (row.id)}
            <li
              class="row"
              class:current={row.id === editor?.data.idea.id}
              data-idea-id={row.id}
              aria-label={row.display_title}
            >
              <span class="name">
                <b>{row.display_title}</b><small>{row.excerpt}</small>
              </span>
              <span>
                {[
                  ...row.tags.map((x) => x.name),
                  row.source === "shared"
                    ? t("ideas.share.label")
                    : (row.story_title ?? t("ideas.live.library")),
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
      <!-- Dưới danh sách, để lượt đọc lại không đẩy các hàng đang hiện (phiếu P-E79). -->
      {@render reading()}
    {:else if loading || updating}
      {@render reading()}
    {:else if !failures.length}
      {#if scene || scope || tag || life !== "all" || use !== "all" || text}
        <EmptyState
          title={t("ideas.no_match.title")}
          description={t("ideas.no_match.description")}
          actions={clearButton}
        />
      {:else}
        <EmptyState
          title={t("ideas.first.title")}
          description={t("ideas.first.description")}
          actions={captureButton}
        />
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
      <div class="detail-head">
        <div>
          <h2 tabindex="-1" bind:this={heading}>
            {idea.title || idea.body.split("\n")[0]}
          </h2>
          <small>{choices.find((c) => c.value === idea.scope_id)?.label}</small>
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
            label={t("ideas.detail.close")}
            disabled={busy}
            onclick={() => void close()}
          />
        </span>
      </div>
      {#if readonly}<p>{t("loi.vault.read_only")}</p>{/if}
      {#if idea.archived}<p>{t("ideas.detail.archived")}</p>{/if}
      {#if !quick}<p>{t("loi.module.off")}</p>{/if}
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
          title={idea.title || (idea.body.split("\n")[0] ?? "")}
          usedIn={edit.data.used_in}
          filter={scope}
          {library}
          {writable}
          bind:refusal={draftRefusal}
          bind:busy
          settle={settleText}
          onerror={(error: unknown, retry: () => void) =>
            failure(error, retry, idea.id)}
        />
      {/key}
      <Dropdown
        label={t("ideas.filter.lifecycle")}
        options={lifecycle.slice(1, -1)}
        value={idea.lifecycle_code}
        disabled={!review || !writable}
        onchange={(v: string) => setLife(idea.id, v)}
      />
      {#if !review}<small>{t("ideas.live.review")}</small>{/if}
      <b>{t("ideas.detail.tags")}</b>
      {#each edit.data.tags as item (item.id)}
        <div>
          {item.name}
          {#if writable}<Button
              label={t("ideas.detail.remove_tag", { name: item.name })}
              onclick={() => link(idea.id, item.id, false)}
            />{/if}
        </div>
      {:else}<small>{t("ideas.detail.no_tag")}</small>{/each}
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
      {#key idea.id}
        <VaultUses
          bind:this={usesPanel}
          {idea}
          title={idea.title || (idea.body.split("\n")[0] ?? "")}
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
      {#if idea.archived}<Button
          label={t("ideas.live.restore")}
          disabled={readonly || !quick || busy || locked || !idea.revision_id}
          onclick={() => restore(idea.id)}
        />
      {:else}<Button
          label={t("ideas.live.archive")}
          disabled={!writable}
          onclick={() => archive(idea.id)}
        />{/if}
    </aside>
    <TagNameDialog
      bind:open={naming}
      title={t("ideas.tag_name.create_title", {
        scope: choices.find((c) => c.value === idea.scope_id)?.label ?? "",
      })}
      submitLabel={t("ideas.tag_name.create")}
      onsubmit={addTag}
    />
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

  .scene {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    overflow-wrap: anywhere;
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
  h2 {
    margin: 0;
    font-size: var(--font-size-heading);
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  textarea {
    display: block;
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2);
    font: inherit;
    color: inherit;
    background: var(--color-bg);
    border: var(--border-width) solid var(--color-line);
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
