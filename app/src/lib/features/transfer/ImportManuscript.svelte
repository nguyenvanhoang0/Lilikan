<!-- Màn xem trước của nhập bản thảo (phiếu P-F66; F8 mục 6, bước 2 đến 4 gộp một màn): cách tách, danh sách Chương, nơi
     nhận và những thứ không giữ được. Không biết lệnh: mọi lựa chọn gửi ra ngoài. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { MAX_FIRST_CHAPTER } from "../../bridge/story-settings";
  import { QUOTE_STYLES } from "../../editor/auto-pair";
  import { t } from "../../i18n/translate";
  import {
    TRANSLATION_LANGUAGES,
    vietnameseLanguageName,
  } from "../../text/languages";
  import type { FileImportPreview } from "../../types/gen/FileImportPreview";
  import type { FileImportQuoteStyle } from "../../types/gen/FileImportQuoteStyle";
  import type { FileImportSplit } from "../../types/gen/FileImportSplit";
  import type { ShelfStory } from "../../types/gen/ShelfStory";
  import type { StoryId } from "../../types/gen/StoryId";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import {
    importEdits,
    knownRows,
    manuscriptRows,
    numberChanges,
    sameSplit,
    splitKey,
    suggestedFirst,
    unplacedRows,
    withDropped,
    type ManuscriptEdits,
  } from "./manuscript";
  import {
    countText,
    filesText,
    laterNote,
    lossTexts,
    numberNotes,
    parseFirst,
    splitName,
    storyTitleOf,
    submitText,
    unplacedNote,
  } from "./manuscript-labels";
  import type { ManuscriptOrder } from "./manuscript-session";
  import {
    destinationOf,
    NEW_VOLUME,
    placementOf,
    placeOf,
    STORY_END,
    takesVolumes,
    volumeName,
    type TargetForm,
    type TargetStory,
  } from "./manuscript-target";
  import ManuscriptList from "./ManuscriptList.svelte";
  import Pane from "./Pane.svelte";
  import type { FocusHandle } from "./transfer";

  interface Props {
    preview: FileImportPreview;
    // Cách tách đang chọn; khác `preview.split` khi lượt đọc chưa xong.
    split: FileImportSplit;
    edits: ManuscriptEdits;
    target: TargetForm;
    // Truyện trên Kệ; `null` khi chưa đọc xong.
    stories: readonly ShelfStory[] | null;
    // Dữ liệu của Truyện đang chọn; `null` khi là Truyện mới hoặc chưa đọc xong.
    story: TargetStory | null;
    // Mã ngôn ngữ mặc định của Thư viện; `null` khi chưa biết.
    language: string | null;
    reading: boolean;
    // Câu lỗi của lượt đọc gần nhất.
    problem: string | null;
    // Tệp đã đổi sau khi xem trước.
    changed: boolean;
    // Đang nhập.
    running: boolean;
    readOnly: boolean;
    // Câu lỗi khi chưa đọc được Kệ hoặc Truyện đang chọn.
    targetProblem: string | null;
    onretarget: () => void;
    onsplit: (split: FileImportSplit) => void;
    ondropblank: (drop: boolean) => void;
    onedit: (edits: ManuscriptEdits) => void;
    ontarget: (change: Partial<TargetForm>) => void;
    onpick: () => void;
    onimport: (order: ManuscriptOrder) => void;
    onback: () => void;
  }

  let {
    preview,
    split,
    edits,
    target,
    stories,
    story,
    language,
    reading,
    problem,
    changed,
    running,
    readOnly,
    targetProblem,
    onretarget,
    onsplit,
    ondropblank,
    onedit,
    ontarget,
    onpick,
    onimport,
    onback,
  }: Props = $props();

  const NEW_STORY = "new_story";
  const PREFIX = "line_prefix";
  const DEFAULT_LANGUAGE = "default";

  const isNew = $derived(target.storyId === null);
  const place = $derived(placeOf(target, story, preview.volumes.length));
  const keepsVolumes = $derived(
    preview.volumes.length > 0 && takesVolumes(target, place),
  );
  const placement = $derived(story === null ? null : placementOf(story, place));
  // Số đầu điền sẵn tính trên các hàng đang chọn; đánh số từ 1 ở lượt này chỉ để biết hàng nào mang số.
  const suggested = $derived(
    suggestedFirst(
      manuscriptRows(preview, edits, keepsVolumes, 1),
      MAX_FIRST_CHAPTER,
    ),
  );
  const typedFirst = $derived(target.first ?? String(suggested));
  const newFirst = $derived(parseFirst(typedFirst));
  const firstNumber = $derived(
    isNew ? (newFirst ?? 1) : (placement?.first ?? 1),
  );
  const rows = $derived(
    manuscriptRows(preview, edits, keepsVolumes, firstNumber),
  );
  const chosen = $derived(rows.filter(({ dropped }) => !dropped));
  const drafts = $derived(chosen.filter(({ kind }) => kind === "draft").length);
  const chapters = $derived(chosen.length - drafts);
  const numbered = $derived(
    chosen.filter(({ number }) => number !== null).length,
  );
  const known = $derived(knownRows(rows));
  const unplaced = $derived(unplacedNote(unplacedRows(rows)));
  const words = $derived(
    chosen
      .flatMap(({ parts }) => parts)
      .reduce((sum, part) => sum + (preview.chapters[part]?.words ?? 0), 0),
  );
  // Chưa biết chỗ đứng trong Truyện thì chưa nói gì về số.
  const notes = $derived(
    !isNew && placement === null
      ? []
      : [
          ...numberNotes(numberChanges(rows, preview.chapters)),
          ...(placement === null ? [] : [laterNote(placement, numbered)]),
        ].filter((note) => note !== null),
  );

  // «Dòng bắt đầu bằng…» luôn có; lõi chỉ gợi ý nó khi đang dùng.
  const splitOptions = $derived([
    ...preview.options
      .filter((option) => option.split.by !== PREFIX)
      .map((option) => ({
        value: splitKey(option.split),
        split: option.split,
        label: t("transfer.manuscript.split.option", {
          name: splitName(option.split, preview.files.length),
          count: countText(option.chapters),
        }),
      })),
    {
      value: PREFIX,
      split: { by: PREFIX, prefix: "" } as const,
      label: t("transfer.manuscript.split.line_prefix"),
    },
  ]);
  const prefix = $derived(split.by === PREFIX ? split.prefix : "");
  const waitingPrefix = $derived(split.by === PREFIX && prefix.trim() === "");
  const settled = $derived(!reading && sameSplit(split, preview.split));

  const storyOptions = $derived([
    { value: NEW_STORY, label: t("transfer.manuscript.new_story") },
    ...(stories ?? []).map(({ story_id, title }) => ({
      value: story_id,
      label: title || t("library.story.untitled"),
    })),
  ]);
  const placeOptions = $derived([
    {
      value: NEW_VOLUME,
      label: t(
        preview.volumes.length > 0
          ? "transfer.manuscript.new_volume_file"
          : "transfer.manuscript.new_volume",
      ),
    },
    { value: STORY_END, label: t("transfer.manuscript.story_end") },
    ...(story?.volumes ?? []).map(({ volume_id, title }, index) => ({
      value: volume_id,
      label: volumeName(index, title),
    })),
  ]);
  const languageTag = $derived(target.language ?? language);
  const languageOptions = $derived([
    ...(language === null
      ? [
          {
            value: DEFAULT_LANGUAGE,
            label: t("transfer.manuscript.language_default"),
          },
        ]
      : []),
    ...[
      ...new Set([
        ...(language === null ? [] : [language]),
        ...TRANSLATION_LANGUAGES,
      ]),
    ].map((tag) => ({ value: tag, label: vietnameseLanguageName(tag) })),
  ]);

  const storyTitle = $derived(target.title ?? storyTitleOf(preview.files));
  const quote = $derived(target.quote ?? preview.quote_style);
  const quoteNote = $derived(
    story !== null &&
      preview.quote_style !== null &&
      preview.quote_style !== story.quoteStyle
      ? t("transfer.manuscript.quote_differs", {
          file: t(`transfer.manuscript.quote_${preview.quote_style}`),
          story: t(`transfer.manuscript.quote_${story.quoteStyle}`),
        })
      : null,
  );

  const losses = $derived(lossTexts(preview.losses));
  const LOSSES_SHOWN = 3;
  let allLosses = $state(false);

  const blocked = $derived(
    readOnly ||
      !settled ||
      chosen.length === 0 ||
      (isNew ? newFirst === null : story === null),
  );

  let prefixBox = $state<HTMLDivElement>();

  async function chooseSplit(value: string): Promise<void> {
    const option = splitOptions.find((item) => item.value === value);
    if (!option) return;
    onsplit(option.split);
    if (option.split.by !== PREFIX) return;
    await tick();
    prefixBox?.querySelector("input")?.focus();
  }

  export function submit(): void {
    if (blocked || running) return;
    onimport({
      ...importEdits(rows, preview, edits),
      destination: destinationOf(target, place, {
        title: storyTitle,
        language: languageTag,
        first: newFirst,
        quote,
      }),
      chapters,
      drafts,
    });
  }

  let listed = $state<FocusHandle>();
  let pane = $state<FocusHandle>();
  // Màn vừa thay hộp chọn tệp, hay vừa nhận tệp khác: trình đọc màn hình đọc từ tiêu đề.
  let heard = "";
  $effect(() => {
    const files = preview.files.map(({ path }) => path).join("\n");
    untrack(() => {
      if (files === heard) return;
      heard = files;
      pane?.focus();
    });
  });
</script>

<Pane wide bind:this={pane} title={t("transfer.manuscript.preview_title")}>
  <p class="summary">
    <strong>{filesText(preview.files)}</strong>
    <span class="note">
      {t("transfer.manuscript.summary", {
        chapters: countText(chapters),
        words: countText(words),
      })}
    </span>
  </p>
  {#if changed}
    <p role="status" data-changed>{t("transfer.manuscript.changed")}</p>
  {/if}
  {#if problem !== null}
    <p class="error" role="alert">{problem}</p>
  {/if}

  <div class="choices">
    <Dropdown
      label={t("transfer.manuscript.split")}
      options={splitOptions}
      value={split.by === PREFIX ? PREFIX : splitKey(split)}
      disabled={running}
      onchange={(value: string) => void chooseSplit(value)}
    />
    {#if preview.has_blank_paragraphs}
      <Checkbox
        label={t("transfer.manuscript.drop_blank")}
        checked={preview.drop_blank_paragraphs}
        disabled={running}
        onchange={ondropblank}
      />
    {/if}
  </div>
  {#if split.by === PREFIX}
    <div class="field" bind:this={prefixBox}>
      <TextField
        label={t("transfer.manuscript.prefix")}
        value={prefix}
        hint={t("transfer.manuscript.empty_prefix")}
        disabled={running}
        oninput={(text: string) => onsplit({ by: PREFIX, prefix: text })}
      />
    </div>
  {/if}

  {#if preview.chapters.length === 0}
    <p class="nothing" role="status">
      {waitingPrefix ? "" : t("transfer.manuscript.empty")}
    </p>
  {:else}
    {#if known.length > 0}
      <div class="known" data-known>
        <p role="status">
          {t("transfer.manuscript.known", { count: countText(known.length) })}
        </p>
        <Button
          label={t("transfer.manuscript.known_drop", {
            count: countText(known.length),
          })}
          disabled={running}
          onclick={() => {
            onedit(withDropped(edits, known, true));
            listed?.focus();
          }}
        />
      </div>
    {/if}
    <div role="status" data-unplaced>
      {#if unplaced !== null}<p class="note">{unplaced}</p>{/if}
    </div>
    <ManuscriptList
      bind:this={listed}
      {preview}
      {rows}
      {edits}
      locked={running}
      busy={reading}
      {onedit}
    />
    {#if chosen.length === 0}
      <p role="status">{t("transfer.manuscript.empty_all")}</p>
    {/if}
  {/if}

  <section aria-label={t("transfer.manuscript.destination")} data-destination>
    <div class="choices">
      <Dropdown
        label={t("transfer.manuscript.destination")}
        options={storyOptions}
        value={target.storyId ?? NEW_STORY}
        disabled={running}
        onchange={(value: string) =>
          ontarget({
            storyId: value === NEW_STORY ? null : (value as StoryId),
            place: null,
          })}
      />
      {#if !isNew}
        <Dropdown
          label={t("transfer.manuscript.place")}
          options={placeOptions}
          value={place}
          disabled={running}
          onchange={(next: string) => ontarget({ place: next })}
        />
      {/if}
    </div>
    {#if targetProblem !== null}
      <div class="choices">
        <span class="error" role="alert">{targetProblem}</span>
        <Button label={t("ui.basic.error_state.retry")} onclick={onretarget} />
      </div>
    {/if}
    {#if isNew}
      <div class="fields">
        <div class="field">
          <TextField
            label={t("transfer.manuscript.story_title")}
            value={storyTitle}
            disabled={running}
            oninput={(title: string) => ontarget({ title })}
          />
        </div>
        <div class="field short">
          <TextField
            label={t("transfer.manuscript.first_number")}
            value={typedFirst}
            error={newFirst === null
              ? t("transfer.manuscript.first_invalid", {
                  max: countText(MAX_FIRST_CHAPTER),
                })
              : undefined}
            disabled={running}
            oninput={(first: string) => ontarget({ first })}
          />
        </div>
      </div>
      <div class="choices">
        <Dropdown
          label={t("transfer.manuscript.language")}
          options={languageOptions}
          value={languageTag ?? DEFAULT_LANGUAGE}
          disabled={running}
          onchange={(tag: string) =>
            ontarget({ language: tag === DEFAULT_LANGUAGE ? null : tag })}
        />
        {#if quote !== null}
          <div class="quote">
            <span aria-hidden="true">{t("transfer.manuscript.quote")}</span>
            <SegmentedControl
              label={t("transfer.manuscript.quote")}
              options={QUOTE_STYLES.map((value) => ({
                value,
                label: t(`library.settings.quote_${value}`),
                disabled: running,
              }))}
              value={quote}
              onchange={(style: FileImportQuoteStyle) =>
                ontarget({ quote: style })}
            />
          </div>
        {/if}
      </div>
    {:else}
      <p class="note">{t("transfer.manuscript.no_translation")}</p>
      <p class="note">{t("transfer.manuscript.no_revision")}</p>
      {#if preview.volumes.length > 0 && !takesVolumes(target, place)}
        <p class="note">{t("transfer.manuscript.volume_dropped")}</p>
      {/if}
      {#if quoteNote !== null}<p class="note">{quoteNote}</p>{/if}
    {/if}
    <div role="status" data-number-notes>
      {#each notes as note (note)}<p class="note">{note}</p>{/each}
    </div>
  </section>

  {#if losses.length > 0}
    <p class="note" data-losses>
      {t("transfer.manuscript.losses", {
        list: (allLosses ? losses : losses.slice(0, LOSSES_SHOWN)).join(", "),
      })}{#if losses.length > LOSSES_SHOWN}{allLosses ? "." : "…"}
        <button
          type="button"
          class="all"
          aria-expanded={allLosses}
          onclick={() => (allLosses = !allLosses)}
        >
          {t(`transfer.manuscript.losses_${allLosses ? "less" : "all"}`)}
        </button>
      {/if}
    </p>
  {/if}

  {#snippet actions()}
    <Button
      label={t("settings.common.cancel")}
      disabled={running}
      onclick={onback}
    />
    <Button
      label={t("transfer.manuscript.choose_other")}
      disabled={running}
      onclick={onpick}
    />
    <Button
      variant="primary"
      label={submitText(chapters, drafts)}
      disabled={blocked}
      busy={running}
      onclick={submit}
    />
  {/snippet}
</Pane>

<style>
  .summary {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    align-items: baseline;
  }

  .error {
    color: var(--color-error);
  }

  .choices,
  .fields {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-4);
    align-items: center;
    margin-block-end: var(--space-3);
  }

  .fields {
    align-items: start;
  }

  .field {
    flex: 1 1 calc(var(--space-6) * 8);
    max-inline-size: calc(var(--space-6) * 14);
    margin-block-end: var(--space-2);
  }

  .short {
    flex: 0 1 calc(var(--space-6) * 6);
  }

  .quote {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    font-size: var(--font-size-secondary);
  }

  .known {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
    align-items: center;
  }

  .known p {
    margin: 0;
  }

  .nothing {
    min-block-size: var(--line-height-body);
    padding-block: var(--space-4);
  }

  .all {
    padding: 0;
    border: none;
    background: none;
    color: var(--color-accent);
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }

  .all:focus-visible {
    border-radius: var(--radius-control);
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
