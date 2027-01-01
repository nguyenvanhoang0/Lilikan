<!-- Xuất Markdown (phiếu P-B85; B4 mục 6, 7): chọn phạm vi và thư mục, thẻ việc nền, rồi kết quả. Màn chỉ nhận dữ liệu
     và hàm xử lý qua props: nguồn là `ExportMarkdownView` (kho thật, phiếu P-B97) hoặc `ExportMarkdownSample`. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import ExportPackage from "./ExportPackage.svelte";
  import JobCard from "./JobCard.svelte";
  import { middlePath, packageDone } from "./labels";
  import Pane from "./Pane.svelte";
  import {
    asksToReplace,
    emptyReason,
    existingFiles,
    type ExportEntry,
    type ExportForm,
    type ExportRequest,
    type ExportResult,
    type ExportScope,
    type ExportStory,
    type FocusHandle,
    type MapTransferError,
    type TransferError,
    type TransferJob,
  } from "./transfer";

  interface Props {
    stories: readonly ExportStory[];
    // Chỗ chọn sẵn khi mở màn; tác giả đổi sau đó.
    initial: Pick<ExportRequest, "story_id" | "scope" | "entry_id"> & {
      readonly include_archived?: boolean;
    };
    directory: string | null;
    situation: ViewState;
    job: TransferJob | null;
    result: ExportResult | null;
    mapError: MapTransferError;
    // Lỗi đọc Quyển và Chương của Truyện đang chọn; `null` là không có lỗi.
    entriesError?: unknown;
    // Lỗi đọc danh sách Truyện (phiếu P-F78): `situation` là `loading`, «Thử lại» gọi `onretry`.
    storiesError?: unknown;
    // Truyện đang chọn, gọi cả lúc mở màn: nguồn đọc Quyển và Chương của Truyện đó.
    onstory?: (storyId: string) => void;
    // Mỗi lần bấm Xuất là một lượt mới.
    onexport: (request: ExportRequest) => void;
    // Nút «Thử lại», «Chạy lại» của thẻ: chạy lại đúng lượt đã gửi.
    onrestart: () => void;
    // Tác giả đồng ý thay các tệp đã có.
    onreplace: () => void;
    onpickdirectory: () => void;
    // Xuất gói của Truyện đang chọn (phiếu P-A90); trống thì màn không có khối gói.
    onpackage?: (form: ExportForm) => void;
    // Vào từ dòng «Xuất gói Truyện…» ở Cài đặt: đứng sẵn ở khối gói.
    focusPackage?: boolean;
    // Chọn nơi lưu khác cho gói vừa lỗi.
    onrechoose?: () => void;
    onopenfolder?: () => void;
    // Lỗi của «Mở thư mục» vừa bấm.
    folderError?: string | null;
    oncancel: () => void;
    // Đóng thẻ việc nền; kết quả đã có thì vẫn giữ.
    ondismiss: () => void;
    onretry: () => void;
    onback: () => void;
  }

  let {
    stories,
    initial,
    directory,
    situation,
    job,
    result,
    mapError,
    entriesError = null,
    storiesError = null,
    onstory,
    onexport,
    onrestart,
    onreplace,
    onpickdirectory,
    onpackage,
    focusPackage = false,
    onrechoose,
    onopenfolder,
    folderError = null,
    oncancel,
    ondismiss,
    onretry,
    onback,
  }: Props = $props();

  const SHOWN_FILES = 2;
  // Số tên tệp mà hộp hỏi và danh sách tệp thừa liệt kê.
  const SHOWN_NAMES = 8;

  let storyId = $state(untrack(() => initial.story_id));
  let scope = $state<ExportScope>(untrack(() => initial.scope));
  let picked = $state(untrack(() => initial.entry_id));
  let includeArchived = $state(
    untrack(() => initial.include_archived ?? false),
  );
  let pane = $state<FocusHandle>();
  let card = $state<FocusHandle>();
  let submitSlot = $state<HTMLElement>();
  let storyField = $state<HTMLElement>();
  let packageBox = $state<FocusHandle>();
  let view = $state<HTMLElement>();

  const loading = $derived(situation === "loading");
  const blocked = $derived(
    loading || situation === "read_only" || situation === "busy",
  );
  const story = $derived(stories.find(({ id }) => id === storyId));
  const loaded = $derived(
    story !== undefined && story.volumes !== null && story.chapters !== null,
  );
  const entries = $derived.by((): readonly ExportEntry[] => {
    if (scope === "volume") return story?.volumes ?? [];
    return scope === "chapter" ? (story?.chapters ?? []) : [];
  });
  // Đổi Truyện hay phạm vi thì mục cũ không còn trong danh sách: lấy mục đầu.
  const entry = $derived(
    entries.find(({ id }) => id === picked) ?? entries[0] ?? null,
  );
  // Phạm vi không có gì để xuất thì nói ngay ở biểu mẫu (phiếu P-G29).
  const empty = $derived(
    !loaded || scope === "chapter"
      ? null
      : emptyReason(scope === "volume" ? entry : story, includeArchived),
  );
  const ready = $derived(
    !blocked &&
      loaded &&
      empty === null &&
      directory !== null &&
      (scope === "story" || entry !== null),
  );
  const asking = $derived(asksToReplace(job?.error));
  const conflicts = $derived(existingFiles(job?.error));
  // Đang hỏi thay tệp thì hộp đã chặn trang; nút «Xuất» phải còn nhận lại focus khi đóng hộp.
  const locked = $derived(job !== null && !asking);
  // Đang đọc danh sách Truyện: ô chưa có dữ liệu thì mờ, còn «Hủy» vẫn bấm được.
  const waiting = $derived(loading && storiesError === null);
  const packageResult = $derived(
    result?.size_bytes === undefined ? null : result,
  );
  const options = (list: readonly ExportEntry[]) =>
    list.map(({ id, label }) => ({ value: id, label }));

  async function focusCard(): Promise<void> {
    await tick();
    card?.focus();
  }

  function submit(): void {
    if (directory === null) return;
    onexport({
      story_id: storyId,
      scope,
      entry_id: scope === "story" ? null : (entry?.id ?? null),
      include_archived: includeArchived,
      replace_existing: false,
      directory,
    });
    void focusCard();
  }

  function submitPackage(): void {
    onpackage?.({
      story_id: storyId,
      scope,
      entry_id: scope === "story" ? null : (entry?.id ?? null),
      include_archived: includeArchived,
    });
    void focusCard();
  }

  function replace(): void {
    onreplace();
    void focusCard();
  }

  // Hộp hỏi mở sau khi việc đã chạy thì chỗ giữ focus trước đó là thẻ đã mất: đưa về nút «Xuất».
  async function keepOld(): Promise<void> {
    const packaging = job?.package === true;
    ondismiss();
    if (packaging) return;
    await tick();
    const page = submitSlot?.ownerDocument;
    if (page?.activeElement === page?.body)
      submitSlot?.querySelector("button")?.focus();
  }

  async function dismiss(): Promise<void> {
    ondismiss();
    await tick();
    pane?.focus();
  }

  // Bảng lỗi chỉ có một nút cho mỗi mã; ở màn này nút chọn nào cũng là chọn thư mục đích.
  function act(action: TransferError["action"]): void {
    if (action === "retry") {
      onrestart();
      void focusCard();
      return;
    }
    if (action === "choose" && job?.package) {
      onrechoose?.();
      void focusCard();
      return;
    }
    void dismiss();
    if (action === "choose") onpickdirectory();
  }

  // Danh sách Truyện vừa đọc xong: lấy chỗ chọn sẵn, lúc dựng màn chưa có.
  $effect.pre(() => {
    if (loading || storyId !== "") return;
    storyId = initial.story_id;
    // Lúc đọc lỗi tác giả vẫn đổi được các ô khác: giữ lựa chọn đó.
    if (scope !== "story" || includeArchived) return;
    scope = initial.scope;
    picked = initial.entry_id;
    includeArchived = initial.include_archived ?? false;
  });

  // «Thử lại» xong thì hộp lỗi mất cùng nút vừa bấm: focus về ô Truyện; tác giả đã sang chỗ khác thì thôi.
  let retrying = $state(false);
  function retryRead(read: () => void): void {
    retrying = true;
    read();
  }
  $effect(() => {
    if (!retrying || !storyField) return;
    if (storiesError !== null || entriesError !== null || loading) return;
    retrying = false;
    const page = storyField.ownerDocument;
    if (page.activeElement === page.body)
      storyField.querySelector("button")?.focus();
  });

  // Thẻ của lượt xuất gói mất đi (tác giả hủy hộp lưu, giữ tệp cũ) thì trả focus về nút vừa bấm.
  let packaging = false;
  $effect(() => {
    if (job !== null) {
      packaging = job.package === true;
      return;
    }
    if (!packaging) return;
    packaging = false;
    void tick().then(() => {
      const page = view?.ownerDocument;
      if (page?.activeElement === page?.body) packageBox?.focus();
    });
  });

  // Vào từ Cài đặt › Dữ liệu: focus ở ô xuất gói, ngay khi danh sách Truyện đọc xong (phiếu P-A90, P-F78).
  let arrived = false;
  $effect(() => {
    if (arrived || loading || !packageBox) return;
    arrived = true;
    if (focusPackage && untrack(() => job) === null)
      void tick().then(() => packageBox?.focus());
  });

  $effect(() => {
    const id = storyId;
    if (id !== "") untrack(() => onstory?.(id));
  });
</script>

{#snippet names(files: readonly string[])}
  <ul class="names">
    {#each files.slice(0, SHOWN_NAMES) as file (file)}
      <li>{file}</li>
    {/each}
    {#if files.length > SHOWN_NAMES}
      <li>
        {t("transfer.export.more_files", { count: files.length - SHOWN_NAMES })}
      </li>
    {/if}
  </ul>
{/snippet}

<div class="view" bind:this={view}>
  <ViewStateNotice state={situation} {onretry} onreopen={onretry} />
  {#if situation !== "locked"}
    {#if result}
      <Pane
        bind:this={pane}
        title={packageResult
          ? packageDone(packageResult)
          : t("transfer.export.done", { count: result.count })}
      >
        <p title={result.directory}>{middlePath(result.directory)}</p>
        {#if result.files.length > 0 && packageResult === null}
          <p>
            {#each result.files.slice(0, SHOWN_FILES) as file, index (file)}
              {#if index > 0}·{/if}
              <code>{file}</code>
            {/each}
            {#if result.files.length > SHOWN_FILES}…{/if}
          </p>
        {/if}
        {#if result.truncated}
          <p class="note">{t("studio.export.truncated_names")}</p>
        {/if}
        {#if result.archived}
          <p>
            {t("transfer.export.done_archived", { count: result.archived })}
          </p>
        {/if}
        {#if result.leftovers?.length}
          <p>{t("transfer.export.leftovers")}</p>
          {@render names(result.leftovers)}
        {/if}
        {#if folderError !== null}
          <p role="alert">{folderError}</p>
        {/if}
        {#snippet actions()}
          <Button label={t("settings.common.close")} onclick={onback} />
          {#if onopenfolder}
            <Button
              label={t("transfer.export.open_folder")}
              onclick={onopenfolder}
            />
          {/if}
        {/snippet}
      </Pane>
    {:else}
      <!-- Khi đã có việc, biểu mẫu giữ nguyên để đối chiếu nhưng không đổi được. -->
      <fieldset disabled={locked}>
        <Pane bind:this={pane} title={t("transfer.export.title")}>
          <p>{t("transfer.export.lead")}</p>
          <div class="field" bind:this={storyField}>
            <span class="label">{t("transfer.export.story")}</span>
            {#if storiesError !== null}
              <div class="control">
                <ErrorState
                  error={storiesError}
                  onretry={() => retryRead(onretry)}
                />
              </div>
            {:else if loading}
              <div aria-busy="true"><LoadingState /></div>
            {:else if stories.length > 0}
              <div class="control dropdown">
                <Dropdown
                  label={t("transfer.export.story")}
                  options={options(stories)}
                  bind:value={storyId}
                  disabled={locked}
                />
              </div>
            {:else}
              <span role="status">{t("transfer.export.empty.story")}</span>
            {/if}
          </div>
          <div class="field">
            <span class="label">{t("transfer.export.scope")}</span>
            <SegmentedControl
              label={t("transfer.export.scope_label")}
              options={(["chapter", "volume", "story"] as const).map(
                (value) => ({
                  value,
                  label: t(`transfer.export.${value}`),
                  disabled: waiting,
                }),
              )}
              value={scope}
              onchange={(value: ExportScope) => (scope = value)}
            />
          </div>
          {#if entriesError !== null}
            <div class="field">
              <span class="label" aria-hidden="true"></span>
              <div class="control">
                <ErrorState
                  error={entriesError}
                  onretry={() => retryRead(() => onstory?.(storyId))}
                />
              </div>
            </div>
          {:else if scope !== "story" && story}
            <div class="field">
              <span class="label">{t(`transfer.export.${scope}`)}</span>
              {#if !loaded}
                <div aria-busy="true"><LoadingState /></div>
              {:else if entry}
                <div class="control dropdown">
                  <Dropdown
                    label={t(`transfer.export.${scope}`)}
                    options={options(entries)}
                    value={entry.id}
                    onchange={(value: string) => (picked = value)}
                    disabled={locked}
                  />
                </div>
              {:else}
                <span role="status">{t(`transfer.export.empty.${scope}`)}</span>
              {/if}
            </div>
          {/if}
          {#if empty !== null}
            <p role="status">
              {#if empty === "archived"}
                {t("transfer.export.empty.archived")}
              {:else if scope === "volume"}
                {t("library.volume.chapters_empty")}
              {:else}
                {t("transfer.export.empty.chapter")}
              {/if}
            </p>
          {/if}
          <div class="field">
            <span class="label">{t("transfer.export.version")}</span>
            <span>{t("transfer.export.version_text")}</span>
          </div>
          <div class="field">
            <span class="label">{t("transfer.export.archived")}</span>
            <Checkbox
              label={t("transfer.export.include_archived")}
              bind:checked={includeArchived}
              disabled={locked || waiting}
            />
          </div>
          <div class="field">
            <span class="label">{t("transfer.export.destination")}</span>
            <span
              class="path"
              class:unset={directory === null}
              title={directory}
              data-path
            >
              {directory === null
                ? t("transfer.export.no_destination")
                : middlePath(directory)}
            </span>
            <Button
              label={t("transfer.export.choose")}
              onclick={onpickdirectory}
            />
          </div>
          {#snippet actions()}
            <Button label={t("settings.common.cancel")} onclick={onback} />
            <span
              bind:this={submitSlot}
              title={directory === null
                ? t("transfer.export.needs_destination")
                : undefined}
            >
              <Button
                variant="primary"
                label={t("transfer.export.submit")}
                disabled={!ready}
                onclick={submit}
              />
            </span>
          {/snippet}
        </Pane>
        {#if onpackage}
          <ExportPackage
            bind:this={packageBox}
            story={story?.label ?? null}
            onexport={submitPackage}
          />
        {/if}
      </fieldset>
    {/if}
  {/if}
</div>

{#if job && !asking && situation !== "locked"}
  <JobCard
    bind:this={card}
    {job}
    doneStatus={packageResult
      ? packageDone(packageResult)
      : t("studio.export.job_done", { count: job.item_count })}
    runningStatus={job.package ? t("transfer.package.running") : undefined}
    {mapError}
    {blocked}
    onaction={act}
    {oncancel}
    {onopenfolder}
    onclose={() => void dismiss()}
  />
{/if}

<Dialog
  open={asking}
  title={t("studio.export.replace_title")}
  oncancel={() => void keepOld()}
>
  <p>{t("studio.export.replace_description")}</p>
  {@render names(conflicts)}
  {#snippet footer()}
    <Button
      label={t("studio.export.keep_old")}
      onclick={() => void keepOld()}
    />
    <Button
      variant="primary"
      label={t("studio.export.replace_confirm")}
      onclick={replace}
    />
  {/snippet}
</Dialog>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  fieldset {
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .field {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    margin-block-start: var(--space-3);
  }

  /* Cột nhãn 130 px của B4 `.fld`. */
  .label {
    flex: 0 0 calc(var(--space-6) * 4);
    color: var(--color-text-muted);
  }

  .control {
    flex: 1;
    min-inline-size: 0;
  }

  /* Nhãn đã ở cột trái nên không lặp trong nút; nút vẫn mang nhãn làm tên truy cập. */
  .dropdown :global(.trigger) {
    inline-size: 100%;
  }

  .dropdown :global(.trigger > .label) {
    display: none;
  }

  .dropdown :global(.trigger > .value) {
    flex: 1;
    text-align: start;
  }

  .path {
    flex: 1;
    box-sizing: border-box;
    min-inline-size: 0;
    overflow: hidden;
    padding: calc(var(--space-1) + var(--border-width)) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .path.unset {
    color: var(--color-text-muted);
  }

  code {
    padding: var(--border-width) var(--space-1);
    border-radius: var(--space-1);
    background: var(--color-bg);
    font-size: var(--font-size-label);
  }

  fieldset:disabled :global([role="radiogroup"]) {
    opacity: 0.6;
  }

  fieldset:disabled :global([role="radiogroup"] label) {
    cursor: default;
  }

  .names {
    margin: var(--space-2) 0 0;
    padding-inline-start: var(--space-5);
    overflow-wrap: anywhere;
  }

  @media (width < 840px) {
    .label {
      flex-basis: 100%;
    }
  }
</style>
