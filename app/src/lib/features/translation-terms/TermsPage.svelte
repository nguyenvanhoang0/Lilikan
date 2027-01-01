<!-- Màn Thuật ngữ bản dịch của một Truyện (phiếu P-E12, A28 mục 1). Mỗi lần chỉ hiện một cặp ngôn ngữ. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import {
    dismissToast,
    showToast,
    type ToastRequest,
  } from "../../shell/toast";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import { foldVi } from "../../text/fold-vi";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { TrTermListRes } from "../../types/gen/TrTermListRes";
  import type { TrTermPair } from "../../types/gen/TrTermPair";
  import type { TrTermRow } from "../../types/gen/TrTermRow";
  import type { TrTermStatus } from "../../types/gen/TrTermStatus";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { errorText, longPair, shortPair, statusName } from "./labels";
  import MissingNames from "./MissingNames.svelte";
  import TermDialog from "./TermDialog.svelte";
  import TermTable from "./TermTable.svelte";
  import {
    fieldsOf,
    openingStatus,
    pairKey,
    samePair,
    TERM_STATUSES,
    type PickedProfile,
    type TermCommands,
    type TermDraft,
    type TermFields,
  } from "./terms";

  interface Props {
    commands: TermCommands;
    story: StoryId;
    readOnly: boolean;
    initialQuery?: string;
    onback: () => void;
    // Trong tab của Soạn thảo: tên đã ở dải tab nên không có đầu trang (A1.2 #119).
    embedded?: boolean;
    // Mở Bộ công cụ của Truyện để bật lại; bản mẫu không có trang đó.
    ontoolset?: () => void;
    // Mở trang hồ sơ Wiki; bản mẫu không có trang đó nên không có lệnh «Mở hồ sơ».
    onopenprofile?: (profileId: string) => void;
    // Lõi báo tính năng đã tắt: bỏ kết quả đã nhớ để trang Truyện ẩn lối vào.
    onoff?: () => void;
  }

  let {
    commands,
    story,
    readOnly,
    initialQuery = "",
    onback,
    embedded = false,
    ontoolset,
    onopenprofile,
    onoff,
  }: Props = $props();

  let root = $state<HTMLElement>();
  let title = $state("");
  let view = $state.raw<TrTermListRes>();
  let error = $state("");
  // Ô Trạng thái của cặp đang xem, chọn ở lượt đọc đầu rồi giữ: duyệt mục đầu tiên không làm bảng tự nhảy ô.
  let status = $state<TrTermStatus>("pending");
  let opened = false;
  let query = $state(untrack(() => initialQuery));
  let changing = $state(false);
  let reads = 0;
  let alive = true;
  // Thông báo sống ở vỏ, còn quyền Hoàn tác chỉ sống cùng màn này.
  let undoToast: ToastRequest | undefined;

  let draft = $state.raw<TermDraft>();
  let dialogOpen = $state(false);
  let dialogKey = $state(0);
  // Một hộp giữ một `op_id` tới khi thành công hoặc đóng: gửi lại sau khi hết giờ chờ không tạo mục thứ hai.
  let dialogOp: OpId | undefined;
  let dialogSent = false;
  let saving = $state(false);
  let dialogError = $state("");
  let invalidFields = $state.raw<readonly string[]>([]);

  const writable = $derived(!readOnly && view?.enabled === true);
  const pair = $derived(view?.pair ?? null);
  const counts = $derived(view?.pairs.find((item) => samePair(item, pair)));
  const pairOptions = $derived(
    (view?.pairs ?? []).map((item) => ({
      value: pairKey(item),
      label: shortPair(item),
      description: longPair(item),
    })),
  );
  const statusOptions = $derived(
    TERM_STATUSES.map((value) => ({
      value,
      label: t("translation_terms.status.count", {
        name: statusName(value),
        count: counts?.[value] ?? 0,
      }),
    })),
  );
  // Bỏ dấu một lần cho mỗi lượt đọc, để gõ ở ô tìm chỉ còn việc so chuỗi.
  const folded = $derived(
    (view?.terms ?? []).map((row) => ({
      row,
      text: [row.source_text, row.target_text, row.note ?? ""].map(foldVi),
    })),
  );
  const rows = $derived.by(() => {
    const needle = foldVi(query.trim());
    return folded
      .filter(
        ({ row, text }) =>
          row.status === status &&
          (!needle || text.some((part) => part.includes(needle))),
      )
      .map(({ row }) => row);
  });

  // Lượt đọc cũ về sau thì bỏ. Lỗi đọc giữ bảng cũ trên màn kèm Thử lại.
  async function load(next: TrTermPair | null = pair): Promise<void> {
    const read = ++reads;
    error = "";
    try {
      const result = await commands.trTermList({
        story_id: story,
        pair: next && {
          source_lang: next.source_lang,
          target_lang: next.target_lang,
        },
      });
      if (read !== reads) return;
      view = result;
      if (!opened) {
        status = openingStatus(
          result.pairs.find((item) => samePair(item, result.pair)),
        );
        opened = true;
      }
    } catch (cause) {
      if (read === reads) error = errorText(cause);
    } finally {
      if (read === reads) changing = false;
    }
  }

  onMount(() => {
    void load();
    // Tên Truyện chỉ để ghi ở đường dẫn; đọc lỗi thì bảng vẫn dùng được.
    commands.storyTitle(story).then(
      (name) => (title = name),
      () => undefined,
    );
    return () => {
      alive = false;
      reads += 1;
      if (undoToast) dismissToast(undoToast);
    };
  });

  function changePair(value: string): void {
    const next = view?.pairs.find((item) => pairKey(item) === value);
    if (!view || !next) return;
    // Đổi cặp thì bỏ cả bảng cũ, không để hàng của cặp trước dưới tên cặp mới.
    view = { ...view, pair: next, terms: [] };
    opened = false;
    query = "";
    changing = true;
    void load(next);
  }

  function noticeOff(cause: unknown): void {
    if (isAppError(cause) && cause.code === "module.off") onoff?.();
  }

  function notify(request: ToastRequest): void {
    if (alive) undoToast = showToast(request);
  }

  // Lỗi thử lại được thì giữ nút Hoàn tác. `undo` trả câu báo khi xong.
  function undoable(message: string, undo: () => Promise<string>): void {
    const onundo = () => {
      void undo()
        .then(
          (done) => notify({ message: done }),
          (cause: unknown) => {
            noticeOff(cause);
            notify({
              message: errorText(cause),
              ...(isAppError(cause) && cause.retry ? { onundo } : {}),
            });
          },
        )
        .then(() => (alive ? load() : undefined));
    };
    notify({ message, onundo });
  }

  function putStatus(term_id: string, next: TrTermStatus) {
    return commands.trTermStatusSet({
      op_id: newOpId(),
      story_id: story,
      term_id,
      status: next,
    });
  }

  const TOAST_KEYS = {
    approved: "translation_terms.toast.approved",
    rejected: "translation_terms.toast.rejected",
    pending: "translation_terms.toast.pending",
  } as const;

  async function setStatus(row: TrTermRow, next: TrTermStatus): Promise<void> {
    const index = rows.indexOf(row);
    try {
      await putStatus(row.term_id, next);
      undoable(
        t(TOAST_KEYS[next], {
          source: row.source_text,
          target: row.target_text,
        }),
        async () => {
          await putStatus(row.term_id, row.status);
          return t("translation_terms.toast.undone");
        },
      );
    } catch (cause) {
      noticeOff(cause);
      notify({ message: errorText(cause) });
    }
    if (!alive) return;
    await load();
    await restoreFocus(index);
  }

  // Hàng vừa rời bảng mang theo focus: đưa về hàng thế chỗ, hết hàng thì về ô tìm.
  async function restoreFocus(index: number): Promise<void> {
    await tick();
    const page = root?.ownerDocument;
    if (!alive || page?.activeElement !== page?.body) return;
    const left = root?.querySelectorAll<HTMLElement>("[data-term]") ?? [];
    const target =
      left[Math.min(index, left.length - 1)] ??
      root?.querySelector<HTMLElement>("input[type='search']");
    target?.focus();
  }

  // Trả nội dung cũ rồi trả trạng thái cũ. Lượt sau lỗi thì mục ở Đề xuất và phải duyệt lại.
  function undoEdit(row: TrTermRow, from: TrTermPair) {
    const save = (fields: Partial<ReturnType<typeof fieldsOf>> = {}) =>
      commands.trTermSave({
        op_id: newOpId(),
        story_id: story,
        term_id: row.term_id,
        ...fieldsOf(row, from),
        ...fields,
      });
    return async (): Promise<string> => {
      let unlinked = false;
      try {
        await save();
      } catch (cause) {
        // Hồ sơ đã xóa vĩnh viễn và mục đã bị gỡ hẳn cùng trả mã này. Lưu lại không kèm hồ sơ phân biệt được: chỉ mục đã
        // gỡ mới lỗi lần nữa, và lỗi đó được báo như thường (P-E70).
        if (
          row.profile_id === null ||
          !isAppError(cause) ||
          cause.code !== "notfound.object"
        )
          throw cause;
        await save({ profile_id: null });
        unlinked = true;
      }
      if (row.status !== "pending") {
        try {
          await putStatus(row.term_id, row.status);
        } catch (cause) {
          noticeOff(cause);
          return t("translation_terms.toast.undone_pending");
        }
      }
      return t(
        unlinked
          ? "translation_terms.toast.undone_unlinked"
          : "translation_terms.toast.undone",
      );
    };
  }

  // Chỉ gỡ được mục còn ở Đề xuất; đã duyệt thì lõi từ chối và mục còn nguyên.
  function undoAdd(term_id: string) {
    return async (): Promise<string> => {
      try {
        await commands.trTermRemove({
          op_id: newOpId(),
          story_id: story,
          term_id,
        });
      } catch (cause) {
        if (isAppError(cause) && cause.code === "conflict.state")
          return t("translation_terms.toast.kept");
        throw cause;
      }
      return t("translation_terms.toast.removed");
    };
  }

  function openDialog(next: TermDraft): void {
    draft = next;
    dialogOp = newOpId();
    dialogSent = false;
    dialogError = "";
    invalidFields = [];
    dialogKey += 1;
    dialogOpen = true;
  }

  function editedText(row: TrTermRow, fields: TermFields): string {
    return t(
      row.status === "pending"
        ? "translation_terms.toast.saved"
        : "translation_terms.toast.saved_pending",
      { source: fields.source_text, target: fields.target_text },
    );
  }

  async function save(fields: TermFields): Promise<void> {
    const row = draft?.row ?? null;
    if (saving || !dialogOp) return;
    saving = true;
    dialogError = "";
    invalidFields = [];
    const from = pair;
    const resent = dialogSent;
    dialogSent = true;
    try {
      const { term_id } = await commands.trTermSave({
        op_id: dialogOp,
        story_id: story,
        term_id: row?.term_id ?? null,
        ...fields,
      });
      dialogOpen = false;
      if (row && from) undoable(editedText(row, fields), undoEdit(row, from));
      else
        undoable(
          t("translation_terms.toast.added", {
            source: fields.source_text,
            target: fields.target_text,
          }),
          undoAdd(term_id),
        );
      // Mục mới ở Đề xuất, nên mở đúng ô đó và bỏ lọc để thấy nó.
      if (!row) {
        status = "pending";
        query = "";
        opened = true;
      }
      if (alive) await load(from ?? fields);
      await restoreFocus(row ? Math.max(0, rows.indexOf(row)) : 0);
    } catch (cause) {
      noticeOff(cause);
      invalidFields =
        (isAppError(cause) && cause.fields?.map(({ field }) => field)) || [];
      dialogError =
        !row && resent && isAppError(cause) && cause.code === "conflict.state"
          ? t("translation_terms.dialog.already_saved")
          : errorText(cause);
    } finally {
      saving = false;
    }
  }

  // Bỏ hộp sau một lượt lỗi: lõi có thể đã ghi, nên đọc lại.
  function abandonDialog(): void {
    if (dialogSent) void load();
  }

  async function unlink(row: TrTermRow): Promise<void> {
    if (!pair) return;
    const from = pair;
    try {
      await commands.trTermSave({
        op_id: newOpId(),
        story_id: story,
        term_id: row.term_id,
        ...fieldsOf(row, from),
        profile_id: null,
      });
      undoable(
        t(
          row.status === "pending"
            ? "translation_terms.toast.unlinked"
            : "translation_terms.toast.unlinked_pending",
          { source: row.source_text },
        ),
        undoEdit(row, from),
      );
    } catch (cause) {
      noticeOff(cause);
      notify({ message: errorText(cause) });
    }
    if (!alive) return;
    const index = rows.indexOf(row);
    await load();
    await restoreFocus(index);
  }

  const add = () =>
    openDialog({ row: null, profile: null, pickProfile: false });
</script>

{#snippet plus()}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 5v14M5 12h14" />
  </svg>
{/snippet}

{#snippet addButton()}
  <Button
    label={t("translation_terms.add")}
    icon={plus}
    variant="primary"
    disabled={!writable}
    onclick={add}
  />
{/snippet}

<section
  class="page"
  bind:this={root}
  aria-label={t("translation_terms.title")}
>
  {#if !embedded}
    <header>
      <div>
        <p class="crumb">
          {title
            ? t("translation_terms.crumb", { story: title })
            : t("translation_terms.module")}
        </p>
        <h1>{t("translation_terms.title")}</h1>
      </div>
      <Button label={t("translation_terms.back")} onclick={onback} />
    </header>
  {/if}

  {#if !view}
    {#if error}
      {@render readError()}
    {:else}
      <LoadingState />
    {/if}
  {:else}
    <div class="tools">
      {#if pair}
        <Dropdown
          label={t("translation_terms.pair.label")}
          options={pairOptions}
          value={pairKey(pair)}
          onchange={changePair}
        />
        <SegmentedControl
          label={t("translation_terms.status.label")}
          options={statusOptions}
          value={status}
          onchange={(value: TrTermStatus) => (status = value)}
        />
        <input
          type="search"
          aria-label={t("translation_terms.search.label")}
          placeholder={t("translation_terms.search.placeholder")}
          bind:value={query}
        />
      {/if}
      <span class="spring"></span>
      {@render addButton()}
    </div>

    {#if !view.enabled}
      <div class="notice" role="status" data-terms-off>
        <b>{t("translation_terms.off.title")}</b>
        <span>{t("translation_terms.off.hint")}</span>
        {#if ontoolset}
          <Button
            label={t("translation_terms.off.toolset")}
            onclick={ontoolset}
          />
        {/if}
      </div>
    {/if}
    {#if readOnly && !embedded}<ViewStateNotice state="read_only" />{/if}
    {#if view.wiki_off}
      <p class="notice" role="status" data-wiki-off>
        {t("translation_terms.wiki_off")}
      </p>
    {/if}
    {#if error}{@render readError()}{/if}

    {#if changing}
      <LoadingState />
    {:else if !pair}
      <EmptyState
        title={t("translation_terms.empty.no_pair")}
        description={t("translation_terms.empty.hint")}
      />
    {:else}
      {#if view.terms.length === 0 && error}
        <!-- Đổi cặp mà đọc lỗi: chưa biết cặp này có thuật ngữ không, dải lỗi ở trên đã nói. -->
      {:else if view.terms.length === 0}
        <EmptyState
          title={t("translation_terms.empty.title", { pair: longPair(pair) })}
          description={t("translation_terms.empty.hint")}
        />
      {:else if rows.length === 0}
        <EmptyState
          title={t("translation_terms.no_match.title")}
          description={query.trim()
            ? t("translation_terms.no_match.query", {
                status: statusName(status),
                query: query.trim(),
              })
            : t("translation_terms.no_match.status", {
                status: statusName(status),
              })}
        >
          {#snippet actions()}
            {#if query.trim()}
              <Button
                label={t("translation_terms.no_match.clear")}
                onclick={() => (query = "")}
              />
            {/if}
          {/snippet}
        </EmptyState>
      {:else}
        <TermTable
          {rows}
          {pair}
          {writable}
          {onopenprofile}
          wikiOff={view.wiki_off}
          viewKey={`${pairKey(pair)}/${status}/${query}`}
          onstatus={(row: TrTermRow, next: TrTermStatus) =>
            void setStatus(row, next)}
          onedit={(row: TrTermRow, pickProfile: boolean) =>
            openDialog({ row, profile: null, pickProfile })}
          onunlink={(row: TrTermRow) => void unlink(row)}
        />
      {/if}
      {#if !view.wiki_off}
        {#key pairKey(pair)}
          <MissingNames
            {commands}
            {story}
            {pair}
            {writable}
            version={view}
            onadd={(profile: PickedProfile) =>
              openDialog({ row: null, profile, pickProfile: false })}
          />
        {/key}
      {/if}
    {/if}
    <p class="foot">{t("translation_terms.foot")}</p>
  {/if}
</section>

{#snippet readError()}
  <div class="read-error" role="alert">
    <b>{t("translation_terms.read_error")}</b>
    <span>{error}</span>
    <Button label={t("translation_terms.retry")} onclick={() => void load()} />
  </div>
{/snippet}

{#if draft}
  {#key dialogKey}
    <TermDialog
      bind:open={dialogOpen}
      {draft}
      {pair}
      terms={view?.terms ?? []}
      {commands}
      {story}
      wikiOff={view?.wiki_off ?? false}
      busy={saving}
      error={dialogError}
      {invalidFields}
      onsave={(fields: TermFields) => void save(fields)}
      onclose={abandonDialog}
    />
  {/key}
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: var(--content-max-width);
    margin-inline: auto;
    padding: var(--space-5) var(--space-6);
  }

  header,
  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  header {
    justify-content: space-between;
    align-items: flex-start;
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font-size: var(--font-size-page-title);
    line-height: 1.3;
  }

  .crumb,
  .foot {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }

  .spring {
    flex: 1;
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }

  /* Ô tìm rộng 260 px như A28 `.ltool .sbox`. */
  input[type="search"] {
    box-sizing: border-box;
    inline-size: 260px;
    block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
  }

  input[type="search"]:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .notice,
  .read-error {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-warning-bg);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .read-error {
    background: var(--color-error-bg);
    color: var(--color-error-text);
  }
</style>
