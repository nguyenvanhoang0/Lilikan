<!-- Màn Thuật ngữ bản dịch của một Truyện (phiếu P-E12, P-F76; A28 mục 1). Mỗi lần chỉ hiện một cặp ngôn ngữ. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import {
    dismissToast,
    showToast,
    type ToastRequest,
  } from "../../shell/toast";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { TrTermListRes } from "../../types/gen/TrTermListRes";
  import type { TrTermMissingListRes } from "../../types/gen/TrTermMissingListRes";
  import type { TrTermPair } from "../../types/gen/TrTermPair";
  import type { TrTermRow } from "../../types/gen/TrTermRow";
  import type { TrTermStatus } from "../../types/gen/TrTermStatus";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { errorText, longPair, shortPair } from "./labels";
  import TermDialog from "./TermDialog.svelte";
  import TermsList from "./TermsList.svelte";
  import {
    fieldsOf,
    listView,
    pairKey,
    samePair,
    type PickedProfile,
    type TermCommands,
    type TermDraft,
    type TermFields,
    type TermsListHandle,
  } from "./terms";

  interface Props {
    commands: TermCommands;
    story: StoryId;
    readOnly: boolean;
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
    onback,
    embedded = false,
    ontoolset,
    onopenprofile,
    onoff,
  }: Props = $props();

  let list = $state<TermsListHandle>();
  let title = $state("");
  let view = $state.raw<TrTermListRes>();
  let error = $state("");
  let missing = $state.raw<TrTermMissingListRes>();
  let missingError = $state("");
  let changing = $state(false);
  let reads = 0;
  let alive = true;
  // Thông báo sống ở vỏ, còn quyền Hoàn tác chỉ sống cùng màn này.
  let undoToast: ToastRequest | undefined;
  // Một lượt đổi trạng thái mỗi lúc: trang đọc chưa sang mục khác thì lần bấm kế vẫn là mục cũ.
  let settingStatus = false;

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
  const pairOptions = $derived(
    (view?.pairs ?? []).map((item) => ({
      value: pairKey(item),
      label: shortPair(item),
      description: longPair(item),
    })),
  );
  const hasEntries = $derived(
    (view?.terms.length ?? 0) + (missing?.profiles.length ?? 0) > 0,
  );

  // Lượt đọc cũ về sau thì bỏ. Lỗi đọc giữ bảng cũ trên màn kèm Thử lại. `shown` là mục cần chọn sau khi đọc xong.
  async function load(
    next: TrTermPair | null = pair,
    shown?: string,
  ): Promise<void> {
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
      if (!samePair(result.pair, pair) || result.wiki_off) missing = undefined;
      view = result;
      changing = false;
      void loadMissing(read, result);
      if (shown === undefined) return;
      // Mục đầu tiên của cặp: danh sách chưa được dựng.
      if (!list) await tick();
      await list?.show(shown);
    } catch (cause) {
      if (read === reads) error = errorText(cause);
    } finally {
      if (read === reads) changing = false;
    }
  }

  // Nhóm «Chưa có tên đích» đọc ngay sau bảng để ô tìm thấy cả nhóm đó; đọc lỗi thì bảng vẫn dùng được.
  async function loadMissing(
    read: number,
    result: TrTermListRes,
  ): Promise<void> {
    missingError = "";
    if (!result.pair || result.wiki_off) return;
    try {
      const found = await commands.trTermMissingList({
        story_id: story,
        source_lang: result.pair.source_lang,
        target_lang: result.pair.target_lang,
      });
      if (read === reads) missing = found;
    } catch (cause) {
      if (read === reads) missingError = errorText(cause);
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
    missing = undefined;
    changing = true;
    void load(next);
  }

  function noticeOff(cause: unknown): void {
    if (isAppError(cause) && cause.code === "module.off") onoff?.();
  }

  function notify(request: ToastRequest): void {
    if (alive) undoToast = showToast(request);
  }

  // Báo lượt ghi lỗi; lỗi thử lại được thì kèm nút gửi lại đúng lượt đó.
  function notifyFailure(
    cause: unknown,
    retry: () => void,
    message = errorText(cause),
  ): void {
    noticeOff(cause);
    notify({
      message,
      ...(isAppError(cause) && cause.retry
        ? { viewLabel: t("translation_terms.retry"), onview: retry }
        : {}),
    });
  }

  // Lỗi thử lại được thì giữ nút Hoàn tác. `undo` trả câu báo khi xong, rồi danh sách về lại đúng mục đó.
  function undoable(
    message: string,
    term_id: string,
    undo: () => Promise<string>,
  ): void {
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
        .then(() => (alive ? load(pair, term_id) : undefined));
    };
    notify({ message, onundo });
  }

  function putStatus(term_id: string, next: TrTermStatus, op_id = newOpId()) {
    return commands.trTermStatusSet({
      op_id,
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

  async function setStatus(
    row: TrTermRow,
    next: TrTermStatus,
    op_id = newOpId(),
  ): Promise<void> {
    if (settingStatus) return;
    settingStatus = true;
    const from = pair;
    const { term_id, source_text: source, target_text: target } = row;
    const reviewing = row.status === "pending" && next === "approved";
    // Duyệt thì sang đề xuất kế, hết đề xuất thì dừng ở mục vừa duyệt; đổi trạng thái khác thì theo mục sang nhóm mới.
    const following = reviewing ? list?.nextPending(term_id) : null;
    const isLast =
      reviewing &&
      !view?.terms.some(
        (term) => term.status === "pending" && term.term_id !== term_id,
      );
    let shown: string | undefined = following ?? term_id;
    try {
      await putStatus(term_id, next, op_id);
      undoable(
        t(isLast ? "translation_terms.toast.all_approved" : TOAST_KEYS[next], {
          source,
          target,
        }),
        term_id,
        async () => {
          await putStatus(term_id, row.status);
          return t("translation_terms.toast.undone");
        },
      );
    } catch (cause) {
      shown = undefined;
      notifyFailure(cause, () => void setStatus(row, next, op_id));
    } finally {
      settingStatus = false;
    }
    if (alive && samePair(from, pair)) await load(pair, shown);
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

  // Chỉ gỡ được mục còn ở Đề xuất; đã duyệt thì lõi từ chối và mục còn nguyên. Mục được duyệt ngay lúc thêm thì đưa
  // về Đề xuất trước.
  function undoAdd(term_id: string, approved: boolean) {
    return async (): Promise<string> => {
      if (approved) await putStatus(term_id, "pending");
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
      return t(
        approved
          ? "translation_terms.toast.removed_term"
          : "translation_terms.toast.removed",
      );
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

  // Mục đã nằm trong bảng ở Đề xuất; lượt duyệt lỗi thì «Thử lại» chỉ duyệt lại, không thêm lần hai.
  async function approveAdded(
    term_id: string,
    fields: TermFields,
    op_id = newOpId(),
  ): Promise<void> {
    const { source_text: source, target_text: target } = fields;
    try {
      await putStatus(term_id, "approved", op_id);
      undoable(
        t("translation_terms.toast.added_approved", { source, target }),
        term_id,
        undoAdd(term_id, true),
      );
    } catch (cause) {
      notifyFailure(
        cause,
        () => void approveAdded(term_id, fields, op_id),
        t("translation_terms.toast.added_not_approved", {
          source,
          reason: errorText(cause),
        }),
      );
    }
    if (alive) await load(fields, term_id);
  }

  async function save(fields: TermFields, approve: boolean): Promise<void> {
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
      if (!row && approve) {
        await approveAdded(term_id, fields);
        return;
      }
      if (row && from)
        undoable(editedText(row, fields), term_id, undoEdit(row, from));
      else
        undoable(
          t("translation_terms.toast.added", {
            source: fields.source_text,
            target: fields.target_text,
          }),
          term_id,
          undoAdd(term_id, false),
        );
      if (alive) await load(from ?? fields, term_id);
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

  async function unlink(row: TrTermRow, op_id = newOpId()): Promise<void> {
    if (!pair) return;
    const from = pair;
    try {
      await commands.trTermSave({
        op_id,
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
        row.term_id,
        undoEdit(row, from),
      );
    } catch (cause) {
      notifyFailure(cause, () => void unlink(row, op_id));
    }
    if (alive) await load(pair, row.term_id);
  }

  const add = (profile: PickedProfile | null) =>
    openDialog({ row: null, profile, pickProfile: false });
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
    onclick={() => add(null)}
  />
{/snippet}

<section class="page" class:embedded aria-label={t("translation_terms.title")}>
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
    {#if pair}
      <div class="tools">
        <Dropdown
          label={t("translation_terms.pair.label")}
          options={pairOptions}
          value={pairKey(pair)}
          onchange={changePair}
        />
        <span class="count">
          {t("translation_terms.count", { count: view.terms.length })}
        </span>
      </div>
    {/if}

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
    {#if readOnly}<ViewStateNotice state="read_only" />{/if}
    {#if view.wiki_off}
      <p class="notice" role="status" data-wiki-off>
        {t("translation_terms.wiki_off")}
      </p>
    {/if}
    {#if error}{@render readError()}{/if}
    {#if missingError}
      <div class="read-error" role="alert">
        <b>{t("translation_terms.missing.read_error")}</b>
        <span>{missingError}</span>
        <Button
          label={t("translation_terms.retry")}
          onclick={() => void load()}
        />
      </div>
    {/if}

    {#if changing}
      <LoadingState />
    {:else if !pair}
      <EmptyState
        title={t("translation_terms.empty.no_pair")}
        description={t("translation_terms.empty.hint")}
        actions={addButton}
      />
    {:else}
      <!-- Đổi cặp mà đọc lỗi: chưa biết cặp này có thuật ngữ không, dải lỗi ở trên đã nói. -->
      {#if view.terms.length === 0 && !error}
        <EmptyState
          title={t("translation_terms.empty.title", { pair: longPair(pair) })}
          description={t("translation_terms.empty.hint")}
          actions={hasEntries ? undefined : addButton}
        />
      {/if}
      {#if hasEntries}
        {#key pairKey(pair)}
          <TermsList
            bind:this={list}
            view={listView(story, pair)}
            {pair}
            terms={view.terms}
            {missing}
            {writable}
            {onopenprofile}
            wikiOff={view.wiki_off}
            onstatus={(row: TrTermRow, next: TrTermStatus) =>
              void setStatus(row, next)}
            onedit={(row: TrTermRow, pickProfile: boolean) =>
              openDialog({ row, profile: null, pickProfile })}
            onunlink={(row: TrTermRow) => void unlink(row)}
            onadd={add}
          />
        {/key}
      {/if}
    {/if}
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
      onsave={(fields: TermFields, approve: boolean) =>
        void save(fields, approve)}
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

  /* Trong tab không có đầu trang: khung vừa chỗ còn lại giữa hàng cặp ngôn ngữ và thanh trạng thái. */
  .embedded {
    --list-reader-height: max(
      calc(var(--space-6) * 10),
      calc(
        100dvh - var(--frame-height, 0px) - 2 * var(--space-8) - var(--space-6)
      )
    );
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
  .count {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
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
