<!-- Nhập gói Lilikan (phiếu P-B85; B4 mục 4, 5, 7): xem trước, chọn cách xử lý mục trùng, rồi thẻ việc nền. Màn chỉ
     nhận dữ liệu và hàm xử lý qua props; phiếu nối lệnh thay nguồn, không sửa màn. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import ConflictTable from "./ConflictTable.svelte";
  import JobCard from "./JobCard.svelte";
  import {
    dayAndClock,
    keptSentence,
    kindName,
    kindTotals,
    takeNotes,
  } from "./labels";
  import Pane from "./Pane.svelte";
  import {
    applyToAll,
    copyStoryRequest,
    importRequest,
    kindSum,
    nothingNew,
    sharedItems,
    type Choices,
    type ImportChoice,
    type ImportForm,
    type ImportItem,
    type ImportPreview,
    type ImportRequest,
    type ImportResult,
    type FocusHandle,
    type MapTransferError,
    type TransferError,
    type TransferJob,
  } from "./transfer";

  interface Props {
    // Trống khi đang kiểm gói.
    preview: ImportPreview | null;
    situation: ViewState;
    job: TransferJob | null;
    // Có khi việc đã xong: khung đổi thành kết quả.
    result: ImportResult | null;
    // Lựa chọn của việc đang có, khi mở lại màn.
    initial?: ImportForm | null;
    mapError: MapTransferError;
    onimport: (request: ImportRequest, form: ImportForm) => void;
    // Chọn gói khác thay gói đang xem.
    onpick: () => void;
    // Kiểm lại gói đang xem.
    onrecheck: () => void;
    oncancel: () => void;
    // Đóng thẻ của việc chưa xong; màn ở lại với các lựa chọn.
    ondismiss: () => void;
    onretry: () => void;
    onback: () => void;
  }

  let {
    preview,
    situation,
    job,
    result,
    initial = null,
    mapError,
    onimport,
    onpick,
    onrecheck,
    oncancel,
    ondismiss,
    onretry,
    onback,
  }: Props = $props();

  // `copy`: chỉ hỏi mục Dùng chung, vì mọi mục khác đi theo bản sao của cả Truyện.
  let step = $state<"preview" | "resolve" | "copy">(
    untrack(() =>
      initial === null || !preview?.items.length
        ? "preview"
        : initial.copyStory
          ? "copy"
          : "resolve",
    ),
  );
  let copyStory = $state(untrack(() => initial?.copyStory ?? false));
  let choices = $state.raw<Choices>(untrack(() => initial?.choices ?? {}));
  // Lựa chọn vừa áp cho tất cả; đổi riêng một mục thì không còn đúng nên bỏ chọn.
  let applied = $state<ImportChoice | "">("");
  let pane = $state<FocusHandle>();
  let card = $state<FocusHandle>();

  const blocked = $derived(situation === "read_only" || situation === "busy");
  // Lõi từ chối cả lượt khi còn trường khác kiểu, kể cả khi chọn Giữ.
  const locked = $derived(blocked || (preview?.conflicts.length ?? 0) > 0);
  const asked = $derived(
    preview === null
      ? []
      : step === "copy"
        ? sharedItems(preview)
        : preview.items,
  );
  const notes = $derived(takeNotes(asked));
  // Chép cả Truyện thì mục trùng hệt của Truyện cũng được chép, không phải dùng lại.
  const reused = $derived(step === "copy" ? 0 : (preview?.same_count ?? 0));
  const keptNames = $derived(result && keptSentence(result.kept));
  const empty = $derived(preview !== null && nothingNew(preview));
  const collisions = $derived(
    preview?.items.filter((item) => item.collides).length ?? 0,
  );
  const counts = $derived(
    preview
      ? ([
          ["new", preview.new_count],
          ["same", preview.same_count],
          ["differs", preview.items.length - collisions],
          ["collides", collisions],
        ] as const)
      : [],
  );

  async function show(next: typeof step): Promise<void> {
    step = next;
    await tick();
    pane?.focus();
  }

  function applyAll(choice: ImportChoice | ""): void {
    if (choice === "") return;
    choices = applyToAll(asked, choices, choice);
    applied = choice;
  }

  function choose(item: ImportItem, choice: ImportChoice): void {
    choices = { ...choices, [item.id]: choice };
    applied = "";
  }

  async function submit(whole = copyStory): Promise<void> {
    if (!preview) return;
    copyStory = whole;
    onimport(
      whole
        ? copyStoryRequest(preview, choices)
        : importRequest(preview, choices),
      { choices, copyStory: whole },
    );
    await tick();
    card?.focus();
  }

  function startCopy(): void {
    if (preview && sharedItems(preview).length > 0) {
      applied = "";
      void show("copy");
    } else void submit(true);
  }

  async function close(): Promise<void> {
    ondismiss();
    await tick();
    pane?.focus();
  }

  function act(action: TransferError["action"]): void {
    if (action === "retry") {
      void submit();
    } else if (action === "review") {
      onrecheck();
      void show("preview");
    } else if (action === "choose") {
      choices = {};
      applied = "";
      onpick();
      void show("preview");
    } else {
      void close();
    }
  }
</script>

{#snippet partial(parts: readonly string[])}
  {#if parts.length > 0}
    <p class="partial">
      {t("transfer.import.partial", { parts: parts.join(", ") })}
    </p>
  {/if}
{/snippet}

{#snippet conflictNotice()}
  {#if preview && preview.conflicts.length > 0}
    <div
      class="notice"
      role="group"
      aria-label={t("transfer.import.conflict.title")}
    >
      <strong>{t("transfer.import.conflict.title")}</strong>
      <ul>
        {#each preview.conflicts as field (field.key)}
          <li>
            {t("transfer.import.conflict.field", {
              field: field.label,
              local: field.local,
              incoming: field.incoming,
            })}
          </li>
        {/each}
      </ul>
      <p>{t("transfer.import.conflict.advice")}</p>
    </div>
  {/if}
{/snippet}

<!-- Chưa có ở B4: ghi Chỗ lệch ở phiếu P-E28. -->
{#snippet storyCopy()}
  {#if preview?.story}
    <div class="copy">
      <Button
        label={t("transfer.import.copy_story")}
        disabled={locked || preview.story.blocked !== null}
        onclick={startCopy}
      />
      {#if preview.story.blocked}
        <small>{preview.story.blocked}</small>
      {/if}
    </div>
  {/if}
{/snippet}

<div class="view">
  <ViewStateNotice state={situation} {onretry} onreopen={onretry} />
  {#if situation !== "locked" && result}
    <Pane
      bind:this={pane}
      title={result.copied === null
        ? t("transfer.import.result_title", { count: kindSum(result.kinds) })
        : t("transfer.import.copied", { title: result.copied })}
    >
      {#if result.kinds.length > 0}
        <p>{kindTotals(result.kinds)}</p>
      {:else if result.copied === null}
        <p>{t("transfer.import.nothing_written")}</p>
      {/if}
      {#if keptNames}
        <p>{keptNames}</p>
      {/if}
      {#if result.unresolved.length > 0}
        <p class="unresolved" role="status">
          {t("transfer.import.unresolved", {
            count: result.unresolved.length,
            names: result.unresolved.join(", "),
          })}
        </p>
      {/if}
      {#snippet actions()}
        {#if result.unresolved.length > 0}
          <Button
            label={t("settings.restore.review_again")}
            onclick={() => act("review")}
          />
        {/if}
        <Button
          variant="primary"
          label={t("settings.common.close")}
          onclick={onback}
        />
      {/snippet}
    </Pane>
  {:else if situation !== "locked"}
    <!-- Khi đã có việc, khung giữ nguyên để đối chiếu nhưng không đổi được. -->
    <fieldset disabled={job !== null}>
      {#if preview === null}
        <Pane bind:this={pane} title={t("transfer.import.preview_title")}>
          <LoadingState label={t("settings.job.verifying")} />
          {#snippet actions()}
            <Button label={t("settings.common.cancel")} onclick={onback} />
          {/snippet}
        </Pane>
      {:else if empty}
        <Pane bind:this={pane} title={t("transfer.import.nothing_new")}>
          <p>{t("transfer.import.nothing_new_text")}</p>
          {@render partial(preview.unsupported)}
          {@render storyCopy()}
          {#snippet actions()}
            <Button
              variant="primary"
              label={t("settings.common.close")}
              onclick={onback}
            />
          {/snippet}
        </Pane>
      {:else if step === "preview"}
        <Pane bind:this={pane} title={t("transfer.import.preview_title")}>
          <p>
            <strong>{preview.file_name}</strong>
            {t("transfer.import.not_written")}
          </p>
          <dl>
            <dt>{t("transfer.import.scope")}</dt>
            <dd>
              {preview.scope}
            </dd>
            <dt>{t("transfer.import.point")}</dt>
            <dd>
              {t("transfer.import.point_text", {
                point: preview.commit_seq,
                date: dayAndClock(preview.created_ms),
              })}
            </dd>
            <dt>{t("transfer.import.kinds")}</dt>
            <dd>
              <ul class="kinds">
                {#each preview.kinds as entry (entry.kind)}
                  <li>
                    {kindName(entry.kind)}:
                    {t("transfer.import.kinds_text", {
                      total:
                        entry.new +
                        entry.same +
                        entry.different +
                        entry.collides,
                      new: entry.new,
                    })}
                  </li>
                {/each}
              </ul>
            </dd>
            {#if preview.missing_links > 0}
              <dt>{t("transfer.import.missing")}</dt>
              <dd>
                {t("transfer.import.missing_links", {
                  count: preview.missing_links,
                })}
              </dd>
            {/if}
          </dl>
          <ul class="stats">
            {#each counts as [kind, count] (kind)}
              <li>
                <strong>{count}</strong>
                {t(`transfer.import.count.${kind}`)}
              </li>
            {/each}
          </ul>
          {#if preview.newer_unreadable}
            <div class="notice" role="note">
              {t("transfer.import.newer_unreadable_folder")}
            </div>
          {/if}
          {@render partial(preview.unsupported)}
          {#if preview.other_library}
            <div class="notice" role="note">
              {t("transfer.import.other_library")}
            </div>
          {/if}
          {@render conflictNotice()}
          {@render storyCopy()}
          {#snippet actions()}
            <Button label={t("settings.common.cancel")} onclick={onback} />
            {#if preview.other_library}
              <Button
                variant="primary"
                label={t("settings.restore.choose_other")}
                onclick={() => act("choose")}
              />
            {:else if preview.items.length > 0}
              <Button
                variant="primary"
                label={t("transfer.import.next")}
                onclick={() => void show("resolve")}
              />
            {:else}
              <Button
                variant="primary"
                label={t("transfer.import.submit")}
                disabled={locked}
                onclick={() => void submit(false)}
              />
            {/if}
          {/snippet}
        </Pane>
      {:else}
        <Pane
          bind:this={pane}
          wide
          title={t(
            step === "copy"
              ? "transfer.import.copy_story_title"
              : "transfer.import.resolve_title",
            { count: asked.length },
          )}
        >
          {#snippet aside()}
            <div class="apply">
              <div class="choices">
                <span aria-hidden="true">{t("transfer.import.apply_all")}</span>
                <SegmentedControl
                  label={t("transfer.import.apply_all")}
                  options={(
                    ["keep_local", "take_incoming", "copy"] as const
                  ).map((value) => ({
                    value,
                    label: t(`transfer.import.apply_all.${value}`),
                  }))}
                  value={applied}
                  onchange={applyAll}
                />
              </div>
              {#if notes.replaced}
                <p class="replaced">{notes.replaced}</p>
              {/if}
            </div>
          {/snippet}
          {@render conflictNotice()}
          {#if step === "copy"}
            <p>{t("transfer.import.copy_story_note")}</p>
          {/if}
          <ConflictTable items={asked} {choices} onchoose={choose} />
          {#if notes.kept || reused > 0}
            <p class="note">
              {notes.kept}
              {#if reused > 0}
                {t("transfer.import.note_same", { count: reused })}
              {/if}
            </p>
          {/if}
          {#snippet actions()}
            <Button
              label={t("settings.common.back")}
              onclick={() => void show("preview")}
            />
            <Button
              variant="primary"
              label={t(
                step === "copy"
                  ? "transfer.import.copy_story"
                  : "transfer.import.submit",
              )}
              disabled={locked}
              onclick={() => void submit(step === "copy")}
            />
          {/snippet}
        </Pane>
      {/if}
    </fieldset>
  {/if}
</div>

{#if job && situation !== "locked"}
  <JobCard
    bind:this={card}
    {job}
    doneStatus={result?.copied != null
      ? t("transfer.import.copied", { title: result.copied })
      : t("transfer.import.done", {
          count: result ? kindSum(result.kinds) : 0,
        })}
    stoppedMessage={(message: string) =>
      t("transfer.import.stopped", { message })}
    {mapError}
    {blocked}
    onaction={act}
    {oncancel}
    onclose={() => void close()}
  />
{/if}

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

  dl {
    display: grid;
    /* Cột nhãn 170 px của B4 `.kv`. */
    grid-template-columns: calc(var(--space-7) * 3 + var(--space-5)) minmax(
        0,
        1fr
      );
    gap: var(--space-2) var(--space-3);
    margin: var(--space-2) 0 0;
  }

  dt {
    color: var(--color-text-muted);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .kinds,
  .notice ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .notice {
    margin-block: var(--space-3);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-error);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
    overflow-wrap: anywhere;
  }

  .notice ul {
    margin-block: var(--space-2);
  }

  .notice p,
  p.unresolved {
    margin-block-end: 0;
  }

  .copy {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    margin-block-start: var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-2);
    margin: var(--space-3) 0 0;
    padding: 0;
    list-style: none;
  }

  .stats li {
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .stats strong {
    display: block;
    color: var(--color-text);
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-writing);
  }

  p.partial {
    margin: var(--space-3) 0 0;
  }

  .apply {
    display: grid;
    gap: var(--space-2);
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  /* Câu báo mất bản cũ nằm ngay dưới nhóm nút và rộng bằng nhóm, không đẩy nhóm khỏi hàng tiêu đề. */
  .apply p.replaced {
    inline-size: 0;
    min-inline-size: 100%;
    margin: 0;
    color: var(--color-text);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* `fieldset` chặn ô chọn; nhãn mờ đi để thấy là chưa đổi được. */
  fieldset:disabled :global([role="radiogroup"]) {
    opacity: 0.6;
  }

  fieldset:disabled :global([role="radiogroup"] label) {
    cursor: default;
  }

  @media (width < 840px) {
    dl {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-1);
    }

    dd {
      margin-block-end: var(--space-2);
    }

    .stats {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
