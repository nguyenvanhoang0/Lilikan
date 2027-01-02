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
  import { storyName, summaryLines, useSummaryLine } from "../ideas/labels";
  import { PendingOp } from "../ideas/pending-op";
  import { readTargets } from "../ideas/use-targets";
  import { toolHost } from "../tool-rail/context";
  import { ideaBook, PlaceWatch } from "./book.svelte";
  import type { Captured } from "../../workspace/idea-capture.svelte";
  import CaptureField from "./CaptureField.svelte";
  import IdeaReader from "./IdeaReader.svelte";
  import { SCOPE_FILTERS, type ScopeFilter } from "./ideas";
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
  let field = $state<{ focus: () => void }>();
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
  // Bản thảo không thuộc Truyện thì không có «Trong Truyện này».
  const filters = $derived(
    SCOPE_FILTERS.filter(
      (value) => value !== "story" || place?.story_id !== null,
    ),
  );
  const filter = $derived(
    filters.includes(book.filter) ? book.filter : "draft",
  );
  const options = $derived(
    filters.map((value) => ({
      value,
      label: t(`idea_capture.panel.scope.${value}`),
      description: value === "draft" ? place?.target.label : undefined,
    })),
  );
  // Khóa dạng chuỗi để chỉ đọc lại khi phạm vi đổi thật.
  const scopeKey = $derived.by(() => {
    if (filter === "all") return JSON.stringify({});
    if (!place) return undefined;
    if (filter === "draft")
      return JSON.stringify({ target_id: place.target.target_id });
    const scope_id = filter === "story" ? place.scope_id : watch.library;
    return scope_id && JSON.stringify({ scope_id });
  });
  const placeError = $derived(
    watch.home?.error ?? (watch.error === undefined ? null : watch.error),
  );

  // Ý đang đọc chỉ thuộc Truyện và kho lúc mở nó: sang Truyện khác thì cột về danh sách.
  const home = $derived(
    place && JSON.stringify([api.vaultFolder(), place.scope_id]),
  );
  const reading = $derived(
    book.readingHome === undefined || !home || book.readingHome === home
      ? book.reading
      : undefined,
  );
  $effect(() => {
    if (!home || book.reading === undefined) return;
    if (book.readingHome === undefined) book.readingHome = home;
    else if (book.readingHome !== home) book.reading = undefined;
  });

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
      ...(JSON.parse(key) as Pick<IdeaListReq, "scope_id" | "target_id">),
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

  onMount(() => () => {
    reads += 1;
  });

  function retryRead(): void {
    // Nút biến mất cùng câu lỗi: focus về ô ghi ý, chưa ghi được thì về bộ lọc.
    if (place && watch.enabled && !readOnly) field?.focus();
    else focusScope();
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

  const focusScope = () =>
    root?.querySelector<HTMLElement>("[data-scope] button")?.focus();

  async function view(ideaId: string, linked: boolean): Promise<void> {
    book.reading = undefined;
    if (!linked) book.filter = place?.story_id === null ? "free" : "story";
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
    else focusScope();
  }

  // Vùng cuộn là của ray, chứa cả cột: nhớ chỗ để Quay lại về đúng thẻ đã bấm.
  let left: { readonly area: Element; readonly top: number } | undefined;
  function openIdea(id: string): void {
    let area: Element | null | undefined = root;
    while (area && area.scrollTop === 0) area = area.parentElement;
    left = area ? { area, top: area.scrollTop } : undefined;
    book.read(id);
  }

  async function backToList(): Promise<void> {
    const id = book.reading;
    book.reading = undefined;
    await tick();
    if (left) left.area.scrollTop = left.top;
    left = undefined;
    const card =
      id &&
      root?.querySelector<HTMLElement>(
        `[data-idea="${CSS.escape(id)}"] button`,
      );
    if (card) card.focus({ preventScroll: true });
    else focusScope();
  }

  async function showStory(): Promise<void> {
    book.filter = place?.story_id === null ? "free" : "story";
    await tick();
    focusScope();
  }

  async function showAll(): Promise<void> {
    book.filter = "all";
    await tick();
    focusScope();
  }

  function openFull(id: string): void {
    const go = () => {
      globalThis.location.hash = `#/p/ideas?id=${encodeURIComponent(id)}`;
    };
    if (tools) tools.leaveWindow(go);
    else go();
  }

  async function allStories(): Promise<IdeaScope[]> {
    const stories: IdeaScope[] = [];
    for (;;) {
      const page = await answered(
        api.libShelfList({
          offset: stories.length,
          limit: null,
          sort: "title_asc",
          title_filter: null,
        }),
      );
      stories.push(
        ...page.stories.map(({ story_id, title }) => ({
          id: story_id,
          label: title || t("library.story.untitled"),
        })),
      );
      if (!page.stories.length || stories.length >= page.total_stories)
        return stories;
    }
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
        : [{ id: idea.scope_id, label: storyName(idea.story_title ?? "") }];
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

  // Chưa có nơi dùng nào, hoặc chỉ qua cảnh của Chương, thì chắc chắn chưa gắn thẳng vào đây.
  function unattached({ use_summary, via_scene_title }: IdeaSummary): boolean {
    const { reference, planned, used } = use_summary;
    return (
      reference + planned + used === 0 ||
      (filter === "draft" && via_scene_title !== undefined)
    );
  }

  // Ý của Truyện khác không gắn được vào đây.
  const fitsHere = (idea: IdeaSummary): boolean =>
    idea.scope_id === watch.library || idea.scope_id === place?.scope_id;

  let marking = false;

  // «Đã dùng ở Chương này» (phiếu P-F45, hàng 17): chưa gắn thì gắn rồi đổi loại, Hoàn tác là gỡ; đã gắn thì Hoàn tác
  // trả loại cũ.
  async function markUsed(idea_id: string): Promise<void> {
    const here = place?.target;
    if (!here || marking) return;
    marking = true;
    const { target_id, label: target } = here;
    const op = new PendingOp();
    try {
      const { uses } = await answered(api.ideaUseList({ idea_id }));
      const use = uses.find((each) => each.target_id === target_id);
      if (use?.use_code === "used") {
        report({ message: t("ideas.attach.exists", { target }) });
        return;
      }
      const attached =
        use ??
        (await op.run("attach", (op_id) =>
          answered(api.ideaUseAttach({ op_id, idea_id, target_id })),
        ));
      if (!use) book.version += 1;
      const { use_id } = attached;
      await setUsed({
        ideaId: idea_id,
        target,
        attached: !use,
        op,
        send: (op_id) =>
          answered(api.ideaUseSet({ op_id, use_id, use_code: "used" })),
        undo: (op_id) =>
          answered<unknown>(
            use
              ? api.ideaUseSet({ op_id, use_id, use_code: use.use_code })
              : api.ideaUseDetach({ op_id, use_id }),
          ),
      });
    } catch (cause) {
      noteOff(cause);
      report({ message: message(cause) });
    } finally {
      marking = false;
    }
  }

  interface Marking {
    readonly ideaId: string;
    readonly target: string;
    // Vừa gắn trong chính lượt này.
    readonly attached: boolean;
    readonly op: PendingOp;
    readonly send: (opId: OpId) => Promise<unknown>;
    readonly undo: (opId: OpId) => Promise<unknown>;
  }

  async function setUsed(mark: Marking): Promise<void> {
    const { ideaId, target, attached, op, send, undo } = mark;
    try {
      await op.run("set", send);
      book.version += 1;
      reportUndo(t("idea_capture.used.done", { target }), ideaId, undo);
    } catch (cause) {
      noteOff(cause);
      report({
        message: attached ? t("idea_capture.used.half") : message(cause),
        viewLabel: t("idea_capture.live.retry"),
        onview: () => void setUsed(mark),
      });
    }
  }

  function offerUndo(target: string, ideaId: string, use_id: string): void {
    reportUndo(t("idea_capture.attach.done", { target }), ideaId, (op_id) =>
      answered(api.ideaUseDetach({ op_id, use_id })),
    );
  }

  function reportUndo(
    note: string,
    ideaId: string,
    send: (opId: OpId) => Promise<unknown>,
  ): void {
    const op = new PendingOp();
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
    report({ message: note, onundo: () => void undo() });
  }
</script>

<div class="panel" bind:this={root}>
  {#if off}
    <OffNotice />
  {:else}
    <CaptureField
      bind:this={field}
      capture={book.panel}
      {place}
      disabled={readOnly || !place || !watch.enabled}
      onsaved={saved}
    />
  {/if}
  <div class="notice" role="status">
    {#if notice}
      {@const { message, onundo, onview, viewLabel } = notice}
      <span>{message}</span>
      {#if onundo}
        <Button
          label={t("idea_capture.panel.undo")}
          onclick={() => answer(onundo)}
        />
      {/if}
      {#if onview}
        <Button
          label={viewLabel ?? t("idea_capture.panel.view")}
          onclick={() => answer(onview)}
        />
      {/if}
    {/if}
  </div>
  {#if reading !== undefined}
    {@const id = reading}
    {#key id}
      <IdeaReader
        ideaId={id}
        version={book.version}
        takeFocus={() => book.takeOpened()}
        onback={() => void backToList()}
        onfull={() => openFull(id)}
      />
    {/key}
  {/if}
  <!-- Đang đọc một ý thì danh sách chỉ ẩn đi, để Quay lại còn nguyên các trang đã mở. -->
  <div class="browse" class:away={reading !== undefined}>
    <div class="scope" data-scope>
      <Dropdown
        label={t("idea_capture.panel.scope")}
        {options}
        value={filter}
        onchange={(value: string) => (book.filter = value as ScopeFilter)}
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
          {@const { title, rest } = summaryLines(idea)}
          <li data-idea={idea.id}>
            <button
              type="button"
              class="text"
              aria-label={t("idea_capture.panel.read", { title })}
              onclick={() => openIdea(idea.id)}
            >
              <b>{title}</b>
              {#if rest}<span class="rest">{rest}</span>{/if}
              {#if idea.via_scene_title !== undefined}
                {@const scene = idea.via_scene_title
                  ? t("idea_capture.panel.via_scene", {
                      scene: idea.via_scene_title,
                    })
                  : t("idea_capture.panel.via_scene_untitled")}
                <small class="scene" data-via-scene title={scene}>
                  {scene}
                </small>
              {/if}
              <small>
                {[
                  t(`idea_capture.lifecycle.${idea.lifecycle_code}`),
                  ...idea.tags.map((tag) => tag.name),
                  useSummaryLine(idea.use_summary),
                ].join(" · ")}
              </small>
            </button>
            <MenuButton
              label={t("idea_capture.panel.menu", {
                title: idea.display_title,
              })}
              items={[
                { id: "open", label: t("idea_capture.live.open_full") },
                {
                  id: "attach",
                  label: t(
                    unattached(idea)
                      ? "idea_capture.panel.attach"
                      : "ideas.detail.attach",
                  ),
                  detail: off ? t("loi.module.off") : undefined,
                  disabled: readOnly || !watch.enabled,
                },
                ...(place && fitsHere(idea)
                  ? [
                      {
                        id: "used",
                        label: t(`idea_capture.used.here_${place.kind}`),
                        detail: off ? t("loi.module.off") : undefined,
                        disabled: readOnly || !watch.enabled,
                      },
                    ]
                  : []),
              ]}
              onselect={(id: string) => {
                if (id === "open") openFull(idea.id);
                else if (id === "used") void markUsed(idea.id);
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
          <b>
            {t(
              place?.kind === "draft"
                ? "idea_capture.panel.empty_draft"
                : "idea_capture.panel.empty",
            )}
          </b>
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
                : `idea_capture.panel.empty_${filter}`,
            )}
          </b>
          {#if filter !== "all"}
            <Button
              label={t("idea_capture.panel.show_all")}
              onclick={() => void showAll()}
            />
          {/if}
        {/if}
      </div>
    {/if}
  </div>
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

  .browse {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .browse.away {
    display: none;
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
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  .text:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .text small {
    display: block;
  }

  .text .scene {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* Thẻ đủ chữ để nhận ra ý; đọc hết thì bấm vào. */
  .text b,
  .rest {
    display: -webkit-box;
    line-clamp: 3;
    -webkit-line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .rest {
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    white-space: pre-line;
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
    border: var(--border-width) dashed var(--color-control-line);
    border-radius: var(--radius-control);
  }
</style>
