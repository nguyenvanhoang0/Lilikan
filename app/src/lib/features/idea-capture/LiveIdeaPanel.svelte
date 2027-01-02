<!--
  Cột Ý tưởng cạnh bản văn trên kho thật (phiếu P-E29; A26 mục 2 `.vcol`): theo khung có focus, đọc theo trang. Chữ
  gõ dở và bộ lọc nằm ở `IdeaBook`, vì cột và cửa sổ lớn là hai bản của cùng một bảng.
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast, type ToastRequest } from "../../shell/toast";
  import type { IdeaCursor } from "../../types/gen/IdeaCursor";
  import type { IdeaListReq } from "../../types/gen/IdeaListReq";
  import type { IdeaSummary } from "../../types/gen/IdeaSummary";
  import type { IdeaUseItem } from "../../types/gen/IdeaUseItem";
  import type { OpId } from "../../types/gen/OpId";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { studioContext } from "../../workspace/studio-context";
  import type { AttachOutcome } from "../ideas/actions";
  import AttachDialog from "../ideas/AttachDialog.svelte";
  import { answered, message } from "../../workspace/idea-writes";
  import {
    DEFAULT_PAGE_SIZE,
    type AttachTarget,
    type IdeaScope,
  } from "../ideas/ideas";
  import { useSummaryLine } from "../ideas/labels";
  import { PendingOp } from "../../bridge/pending-op";
  import { readTargets } from "../ideas/use-targets";
  import { toolHost } from "../tool-rail/context";
  import { ideaBook, PlaceWatch, type PanelFilter } from "./book.svelte";
  import type { Captured } from "../../workspace/idea-capture.svelte";
  import { readShelfStories } from "../../workspace/shelf-pages";
  import CaptureField from "./CaptureField.svelte";
  import { SCOPE_FILTERS } from "./ideas";
  import OffNotice from "./OffNotice.svelte";

  // eslint-disable-next-line no-empty-pattern -- Cột không dùng tham số của tuyến.
  let {}: FeatureViewProps = $props();

  const api = appCommands();
  const studio = studioContext();
  const tools = toolHost();
  const book = ideaBook(api);
  const watch = new PlaceWatch(
    api,
    studio,
    () => studio.target,
    () => book.version,
  );
  const pending = new PendingOp();

  let root = $state<HTMLElement>();
  let items = $state.raw<readonly IdeaSummary[]>([]);
  let next = $state.raw<IdeaCursor | null>(null);
  let loading = $state(true);
  let failure = $state("");
  // Danh sách đang hiện thuộc bộ lọc nào; đổi khung thì không để ý của Chương cũ đứng đó.
  let shownKey = $state<string>();
  let reads = 0;
  // Kết quả hiện ngay trong bảng khi bảng nằm trong cửa sổ lớn.
  let notice = $state.raw<ToastRequest>();
  let attaching = $state(false);
  let subject = $state.raw<{
    idea: IdeaSummary;
    uses: readonly IdeaUseItem[];
    stories: readonly IdeaScope[];
    initial: { storyId: string; targetId: string } | undefined;
  }>();

  const place = $derived(watch.place);
  const readOnly = $derived(api.readOnly());
  const off = $derived(watch.enabled === false);
  const scene = $derived(
    book.scene?.doc_id === studio.target.doc_id ? book.scene : undefined,
  );
  // Bản thảo không thuộc Truyện thì không có «Trong Truyện này».
  const filters = $derived<readonly PanelFilter[]>([
    ...(scene ? (["scene"] as const) : []),
    ...SCOPE_FILTERS.filter(
      (value) => value !== "story" || place?.story_id !== null,
    ),
  ]);
  const filter = $derived(
    filters.includes(book.filter) ? book.filter : "draft",
  );
  const options = $derived(
    filters.map((value) => ({
      value,
      label:
        value !== "scene"
          ? t(`idea_capture.panel.scope.${value}`)
          : scene?.title
            ? t("idea_capture.panel.scope.scene", { scene: scene.title })
            : t("idea_capture.panel.scope.scene_untitled"),
      description: value === "draft" ? place?.target.label : undefined,
    })),
  );
  // Khóa dạng chuỗi để chỉ đọc lại khi phạm vi đổi thật.
  const scopeKey = $derived.by(() => {
    if (filter === "all") return JSON.stringify({});
    if (!place) return undefined;
    // Đúng các ý mà dòng ở cảnh đã đếm: của Truyện này, chưa Đã dùng ở cảnh.
    if (filter === "scene")
      return JSON.stringify({
        scope_id: place.scope_id,
        target_id: scene?.scene_id,
        use_code: "unused",
      });
    if (filter === "draft")
      return JSON.stringify({ target_id: place.target.target_id });
    const scope_id = filter === "story" ? place.scope_id : watch.library;
    return scope_id && JSON.stringify({ scope_id });
  });
  const placeError = $derived(
    watch.home?.error ?? (watch.error === undefined ? null : watch.error),
  );

  $effect(() => {
    const key = scopeKey;
    void book.version;
    untrack(() => void load(key));
  });

  async function load(key = scopeKey, cursor?: IdeaCursor): Promise<void> {
    const read = ++reads;
    failure = "";
    if (key !== shownKey) {
      items = [];
      next = null;
    }
    if (!key) return;
    const request: IdeaListReq = {
      ...(JSON.parse(key) as Pick<
        IdeaListReq,
        "scope_id" | "target_id" | "use_code"
      >),
      archived: false,
      limit: DEFAULT_PAGE_SIZE,
    };
    // Đọc lại sau một lượt ghi thì giữ đủ các trang đã mở.
    const keep = cursor ? 0 : items.length;
    loading = true;
    try {
      const found = await api.ideaList({ ...request, cursor });
      const rows = [...found.items];
      let after = found.next;
      while (after && rows.length < keep) {
        if (read !== reads) return;
        const page = await api.ideaList({ ...request, cursor: after });
        rows.push(...page.items);
        after = page.next;
      }
      if (read !== reads) return;
      items = cursor ? [...items, ...rows] : rows;
      next = after;
      shownKey = key;
    } catch (cause) {
      if (read === reads) failure = message(cause);
    } finally {
      if (read === reads) loading = false;
    }
  }

  onMount(() => {
    if (book.arriving) {
      book.arriving = false;
      void tick().then(focusFilter);
    }
    return () => {
      reads += 1;
    };
  });

  const focusFilter = (): void =>
    root?.querySelector<HTMLElement>("[data-scope] button")?.focus();

  function retryRead(): void {
    if (watch.home?.error) studio.retryHome(studio.target);
    void watch.read();
    void load();
  }

  // Hộp thoại đang mở che thông báo chung và chặn bấm vào nó.
  function report(request: ToastRequest): void {
    if (root?.closest("dialog")) notice = request;
    else showToast(request);
  }

  function answer(action: () => void): void {
    notice = undefined;
    action();
  }

  function saved({ ideaId, target, place }: Captured): void {
    if (book.panel.unlinked.length > 0) return;
    report({
      message: target
        ? t("idea_capture.live.saved", { target })
        : t("idea_capture.panel.saved", {
            scope: place?.scope_label ?? t("idea_capture.live.library"),
          }),
      viewLabel: t("idea_capture.panel.view"),
      onview: () => void view(ideaId, target !== undefined),
    });
  }

  async function view(ideaId: string, linked: boolean): Promise<void> {
    if (!linked) book.filter = place?.story_id === null ? "free" : "story";
    else if (filter === "scene") book.filter = "draft";
    await tick();
    await load();
    await focusIdea(ideaId);
  }

  // Nút vừa bấm biến mất cùng thông báo: focus về ⋯ của ý, hoặc về bộ lọc khi ý không còn trong danh sách.
  async function focusIdea(ideaId: string): Promise<void> {
    await tick();
    const card = root?.querySelector<HTMLElement>(
      `[data-idea="${CSS.escape(ideaId)}"] button`,
    );
    if (card) card.focus();
    else focusFilter();
  }

  async function showStory(): Promise<void> {
    book.filter = place?.story_id === null ? "free" : "story";
    await tick();
    focusFilter();
  }

  function openFull(id: string): void {
    const go = () => {
      globalThis.location.hash = `#/p/ideas?id=${encodeURIComponent(id)}`;
    };
    if (tools) tools.leaveWindow(go);
    else go();
  }

  async function allStories(): Promise<IdeaScope[]> {
    const { stories } = await readShelfStories(
      (req) => answered(api.libShelfList(req)),
      "title_asc",
    );
    return stories.map(({ story_id, title }) => ({
      id: story_id,
      label: title || t("library.story.untitled"),
    }));
  }

  // Ý của Truyện chỉ gắn trong Truyện đó; ý của Thư viện gắn được ở mọi Truyện và ở bản thảo đang mở.
  async function openAttach(idea: IdeaSummary): Promise<void> {
    const here = place;
    pending.reset();
    try {
      const { uses } = await answered(api.ideaUseList({ idea_id: idea.id }));
      const shared = idea.scope_id === watch.library;
      const stories = shared
        ? [
            ...(await allStories()),
            ...(here?.story_id === null
              ? [{ id: here.scope_id, label: here.scope_label }]
              : []),
          ]
        : [{ id: idea.scope_id, label: idea.story_title ?? "" }];
      subject = {
        idea,
        uses,
        stories,
        initial:
          here && stories.some(({ id }) => id === here.scope_id)
            ? { storyId: here.scope_id, targetId: here.target.target_id }
            : undefined,
      };
      attaching = true;
    } catch (cause) {
      report({ message: message(cause) });
    }
  }

  function targetsOf(storyId: string): Promise<readonly AttachTarget[]> {
    if (storyId !== watch.library) return readTargets(api, storyId);
    return Promise.resolve(
      place?.story_id === null
        ? [
            {
              id: place.target.target_id,
              kind: "draft",
              label: place.target.label,
            },
          ]
        : [],
    );
  }

  function noteOff(cause: unknown): void {
    if (!isAppError(cause) || cause.code !== "module.off") return;
    api.features.invalidate();
    book.version += 1;
  }

  async function attach({
    id: target_id,
    label: target,
  }: AttachTarget): Promise<AttachOutcome> {
    const idea_id = subject?.idea.id;
    if (idea_id === undefined) return message(undefined);
    try {
      const { use_id, created } = await pending.run(target_id, (op_id) =>
        answered(api.ideaUseAttach({ op_id, idea_id, target_id })),
      );
      book.version += 1;
      return () => {
        void focusIdea(idea_id);
        if (created) offerUndo(target, idea_id, use_id);
        else report({ message: t("ideas.attach.exists", { target }) });
      };
    } catch (cause) {
      noteOff(cause);
      return message(cause);
    }
  }

  function offerUndo(target: string, ideaId: string, use_id: string): void {
    const op = new PendingOp();
    const send = (op_id: OpId) =>
      answered(api.ideaUseDetach({ op_id, use_id }));
    async function undo(): Promise<void> {
      try {
        await op.run("undo", send);
        book.version += 1;
        await focusIdea(ideaId);
      } catch (cause) {
        noteOff(cause);
        report({ message: message(cause), onundo: () => void undo() });
      }
    }
    report({
      message: t("idea_capture.attach.done", { target }),
      onundo: () => void undo(),
    });
  }
</script>

<div class="panel" bind:this={root}>
  {#if off}
    <OffNotice />
  {:else}
    <CaptureField
      capture={book.panel}
      {place}
      disabled={readOnly || !place || !watch.enabled}
      onsaved={saved}
    />
  {/if}
  <div class="notice" role="status">
    {#if notice}
      {@const { message, onundo, onview } = notice}
      <span>{message}</span>
      {#if onundo}
        <Button
          label={t("idea_capture.panel.undo")}
          onclick={() => answer(onundo)}
        />
      {/if}
      {#if onview}
        <Button
          label={t("idea_capture.panel.view")}
          onclick={() => answer(onview)}
        />
      {/if}
    {/if}
  </div>
  <div class="scope" data-scope>
    <Dropdown
      label={t("idea_capture.panel.scope")}
      {options}
      value={filter}
      onchange={(value: string) => (book.filter = value as PanelFilter)}
    />
  </div>
  {#if placeError || failure}
    <div class="empty" role="alert">
      <span>{failure || message(placeError)}</span>
      <Button label={t("idea_capture.live.retry")} onclick={retryRead} />
    </div>
  {/if}
  {#if items.length > 0}
    <ul aria-label={t("idea_capture.panel.list")}>
      {#each items as idea (idea.id)}
        <li data-idea={idea.id}>
          <div class="text">
            <b>{idea.display_title}</b>
            {#if idea.via_scene_title !== undefined}
              <small data-via-scene>
                {idea.via_scene_title
                  ? t("idea_capture.panel.via_scene", {
                      scene: idea.via_scene_title,
                    })
                  : t("idea_capture.panel.via_scene_untitled")}
              </small>
            {/if}
            <small>
              {[
                t(`idea_capture.lifecycle.${idea.lifecycle_code}`),
                ...idea.tags.map((tag) => tag.name),
                useSummaryLine(idea.use_summary),
              ].join(" · ")}
            </small>
          </div>
          <MenuButton
            label={t("idea_capture.panel.menu", { title: idea.display_title })}
            items={[
              { id: "open", label: t("idea_capture.live.open_full") },
              {
                id: "attach",
                label: t("idea_capture.panel.attach"),
                detail: off ? t("loi.module.off") : undefined,
                disabled: readOnly || !watch.enabled,
              },
            ]}
            onselect={(id: string) => {
              if (id === "open") openFull(idea.id);
              else void openAttach(idea);
            }}
          >
            <span aria-hidden="true">⋯</span>
          </MenuButton>
        </li>
      {/each}
    </ul>
    {#if next}
      <div>
        <Button
          label={t("idea_capture.live.more")}
          disabled={loading}
          onclick={() => next && void load(scopeKey, next)}
        />
      </div>
    {/if}
  {:else if placeError || failure}
    <!-- Câu lỗi ở trên đã nói thay. -->
  {:else if loading || shownKey !== scopeKey}
    <p class="loading" role="status">{t("idea_capture.live.loading")}</p>
  {:else}
    <div class="empty">
      {#if filter === "draft"}
        <b>{t("idea_capture.panel.empty")}</b>
        {#if place?.story_id !== null}
          <Button
            label={t("idea_capture.panel.show_story")}
            onclick={() => void showStory()}
          />
        {/if}
      {:else}
        <b>
          {t(
            filter === "all"
              ? "idea_capture.empty"
              : "idea_capture.panel.no_match",
          )}
        </b>
      {/if}
    </div>
  {/if}
  <div class="footer">
    <Button
      label={t("idea_capture.panel.library")}
      onclick={() => {
        const go = () => {
          globalThis.location.hash = "#/p/ideas";
        };
        if (tools) tools.leaveWindow(go);
        else go();
      }}
    />
  </div>
</div>

<AttachDialog
  bind:open={attaching}
  title={subject?.idea.display_title ?? ""}
  stories={subject?.stories ?? []}
  attached={subject?.uses ?? []}
  initial={subject?.initial}
  load={targetsOf}
  onsubmit={attach}
/>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    box-sizing: border-box;
    min-block-size: 100%;
    /* Viền focus của ô nhập không bị vùng cuộn cắt. */
    padding-block: var(--space-1);
  }

  .notice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Vẫn ở trong cây truy cập để câu tới sau được đọc, nhưng không chiếm khoảng cách. */
  .notice:empty {
    position: absolute;
  }

  /* A26 `.vcol .dd-btn`: rộng hết cột, mũi tên ở mép phải. */
  .scope {
    display: grid;
    /* Cho cột co dưới bề rộng chữ, để nút cắt bằng «…» thay vì tràn khung. */
    grid-template-columns: minmax(0, 1fr);
  }

  .scope :global(.chevron) {
    margin-inline-start: auto;
  }

  /* A26 `.vft`: đáy cột, sát phải. */
  .footer {
    display: flex;
    justify-content: flex-end;
    margin-block-start: auto;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .text {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  b {
    display: block;
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .loading {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-3);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-control);
  }
</style>
