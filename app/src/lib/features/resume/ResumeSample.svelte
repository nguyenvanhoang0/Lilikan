<!--
  Thẻ Viết tiếp và nơi mở tới trên dữ liệu mẫu (phiếu P-B76; A24 §5), xem ở `#/p/resume`. Tham số: `case` chọn ca
  dự phòng, `save=error` cho lưu lỗi, `hidden=1` ẩn thanh trạng thái, `state` chọn tình huống.
-->
<script lang="ts">
  import { tick } from "svelte";
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../../editor/create-editor";
  import DocEditor from "../../editor/DocEditor.svelte";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { RESUME_CASES } from "./resume";
  import ResumeCard from "./ResumeCard.svelte";
  import ResumeNotice from "./ResumeNotice.svelte";
  import {
    sampleResume,
    statusItems,
    statusValues,
    STORY_TITLE,
    toggleStatusItem,
    VOLUME_TITLE,
    type OpenedDoc,
    type WritingPlace,
  } from "./sample";
  import StatusBar from "./StatusBar.svelte";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const resumeCase = $derived(
    RESUME_CASES.find((name) => name === params.get("case")) ?? null,
  );
  const book = $derived(
    sampleResume(situation, resumeCase, params.get("save") === "error"),
  );
  const editable = $derived(
    situation !== "read_only" && situation !== "busy" && situation !== "locked",
  );

  let screen = $state<HTMLElement>();
  let host = $state<{ docEditor(): DocEditorApi | null }>();
  let opened = $state.raw<OpenedDoc | null>(null);
  let place = $state.raw<WritingPlace | null>(null);

  // Đổi ca hay tình huống bằng địa chỉ thì bắt đầu lại ở thẻ.
  $effect(() => {
    void book;
    return () => {
      opened = null;
      place = null;
    };
  });

  // Rời tài liệu theo đường nào thì chữ còn chờ cũng được lưu ngay.
  $effect(() => {
    if (!opened) return;
    const current = book;
    return () => void current.flush();
  });

  // Đoạn có con trỏ, tính từ 1 trên các đoạn văn của Doc.
  function readPlace(api: DocEditorApi): { paragraph: number; total: number } {
    const { doc, selection } = api.editor.state;
    let paragraph = 0;
    let total = 0;
    doc.forEach((node, offset) => {
      if (node.type.name !== "paragraph") return;
      total += 1;
      if (offset < selection.head) paragraph = total;
    });
    return { paragraph: Math.max(1, paragraph), total };
  }

  function track(api: DocEditorApi, doc: OpenedDoc): void {
    const { paragraph, total } = readPlace(api);
    place = {
      content: api.getContent(),
      paragraph,
      paragraphs: total,
      version: doc.version,
      isMain: doc.isMain,
    };
  }

  $effect(() => {
    const api = host?.docEditor();
    if (!api || !opened) return;
    const doc = opened;
    api.editor.setEditable(editable, false);
    book.begin(api.getContent());
    putCaret(api, doc.paragraph);
    track(api, doc);
    const read = () => track(api, doc);
    api.editor.on("transaction", read);
    return () => api.editor.off("transaction", read);
  });

  function putCaret(api: DocEditorApi, paragraph: number): void {
    let seen = 0;
    let target: { position: number; end: number } | undefined;
    api.editor.state.doc.forEach((node, offset) => {
      if (node.type.name !== "paragraph") return;
      seen += 1;
      if (seen === paragraph)
        target = { position: offset, end: offset + node.nodeSize - 1 };
    });
    if (!target) return;
    api.editor.commands.setTextSelection(target.end);
    if (editable) api.editor.view.focus();
    else screen?.querySelector("h1")?.focus();
    const node = api.editor.view.nodeDOM(target.position);
    if (node instanceof HTMLElement) node.scrollIntoView({ block: "nearest" });
  }

  function change(content: DocContent): void {
    const api = host?.docEditor();
    if (api) book.edit(content, readPlace(api).paragraph);
  }

  async function back(): Promise<void> {
    opened = null;
    place = null;
    await tick();
    focusCard();
  }

  const focusCard = () =>
    screen?.querySelector<HTMLElement>("[data-resume-card] button")?.focus();

  function leaveBar(): void {
    const api = host?.docEditor();
    if (api) api.editor.view.focus();
    else focusCard();
  }

  function viewArchive(doc: OpenedDoc): void {
    showToast({
      message: t(
        doc.notice === "lost_doc"
          ? "resume.sample.archive_doc"
          : "resume.sample.archive_version",
        { no: doc.chapterNo, version: doc.labels.version ?? "" },
      ),
    });
  }
</script>

<div class="screen" bind:this={screen}>
  {#if situation === "loading"}
    <div class="page"><LoadingState /></div>
  {:else}
    {#if opened}
      {@const doc = opened}
      <div class="page">
        <div class="head">
          <div>
            <p class="crumb">
              {t("resume.doc.crumb", {
                story: STORY_TITLE,
                volume: VOLUME_TITLE,
              })}
            </p>
            <h1 tabindex="-1">
              {t("resume.chapter", {
                no: doc.chapterNo,
                title: doc.chapterTitle,
              })}
            </h1>
            <div class="chips">
              <span class="chip">
                {t("resume.doc.version", {
                  version: doc.version,
                  kind: t(
                    doc.isMain ? "resume.version.main" : "resume.version.draft",
                  ),
                })}
              </span>
              <span class="chip branch">{t("resume.doc.trunk")}</span>
            </div>
          </div>
          <Button label={t("resume.doc.back")} onclick={() => void back()} />
        </div>
        <ViewStateNotice state={situation} />
        {#if doc.notice}
          <ResumeNotice
            name={doc.notice}
            labels={doc.labels}
            onarchive={() => viewArchive(doc)}
          />
        {/if}
        {#if doc.fromToc}
          <p class="note" role="note">{t("resume.doc.from_toc")}</p>
        {/if}
        <div class="paper">
          {#key doc}
            <DocEditor
              bind:this={host}
              content={doc.content}
              label={t("resume.doc.editor", { chapter: doc.chapterTitle })}
              lang="vi"
              onChange={change}
            />
          {/key}
        </div>
      </div>
    {:else}
      <div class="page">
        <h1>{t("resume.library")}</h1>
        <ViewStateNotice state={situation} />
        <ResumeCard
          story={STORY_TITLE}
          point={book.card}
          onresume={() => (opened = book.resume())}
        />
        <section aria-labelledby="resume-toc">
          <h2 id="resume-toc">
            {t("resume.toc.title", { volume: VOLUME_TITLE })}
          </h2>
          <ul>
            {#each book.toc as row (row.docId)}
              {@const draft = book.draftOf(row.docId)}
              <li>
                <span class="no">{row.no}</span>
                <b>{row.title}</b>
                <small>
                  {draft === null
                    ? t("resume.toc.main", { version: row.main })
                    : t("resume.toc.main_and_draft", {
                        version: row.main,
                        draft,
                      })}
                </small>
                <button
                  type="button"
                  class="open"
                  aria-label={t("resume.toc.open_chapter", {
                    chapter: row.title,
                  })}
                  onclick={() => (opened = book.openMain(row.docId))}
                >
                  {t("resume.toc.open")}
                </button>
              </li>
            {/each}
          </ul>
        </section>
      </div>
    {/if}
    <div class="foot">
      <StatusBar
        save={book.save}
        savedAt={book.savedAt}
        values={statusValues(place)}
        enabled={statusItems}
        hidden={params.get("hidden") === "1"}
        backupError={params.get("backup") === "error"}
        readOnly={!editable}
        ontoggle={toggleStatusItem}
        onitem={(id) => showToast({ message: t(`resume.status.tip.${id}`) })}
        onretry={() => book.retry()}
        onbackup={() =>
          showToast({ message: t("resume.status.tip.last_backup") })}
        onleave={leaveBar}
      />
    </div>
  {/if}
</div>

<style>
  .screen {
    display: flex;
    flex-direction: column;
    min-block-size: calc(100vh - var(--frame-height) - var(--space-7));
  }

  /* Cột 760 px của A24 `.vt-card`, `.vt-toc`. */
  .page {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-4);
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: calc(
      10 * var(--space-8) + 3 * var(--space-6) + var(--space-2)
    );
    padding: var(--space-5) var(--space-6);
  }

  .foot {
    position: sticky;
    inset-block-end: 0;
  }

  h1 {
    margin: 0;
    font-family: var(--font-writing);
    font-size: var(--paper-title-size);
    font-weight: var(--font-weight-medium);
    line-height: 1.15;
  }

  h1:focus {
    outline: none;
  }

  h2 {
    margin: 0 0 var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  ul {
    margin: 0;
    padding: 0;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--control-height) + var(--space-3));
    padding: var(--space-1) var(--space-3);
    font-size: var(--font-size-secondary);
  }

  li + li {
    border-block-start: var(--border-width) solid var(--color-line);
  }

  .no {
    inline-size: var(--space-5);
    color: var(--color-text-muted);
    font-variant-numeric: tabular-nums;
  }

  li small {
    flex: 1;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  .open {
    block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  .open:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .crumb {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-block-start: var(--space-2);
  }

  .chip {
    padding: var(--space-1) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-pill);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .branch {
    background: var(--color-bg);
  }

  .note {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .paper {
    padding: var(--space-4) var(--space-5);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-paper);
    background: var(--color-paper);
    box-shadow: var(--shadow-paper);
    counter-reset: paragraph;
  }

  /* Số đoạn ở lề trái như A24 `.vt-paper small`. */
  .paper :global(.ProseMirror > p) {
    position: relative;
    padding-inline-start: var(--space-6);
    counter-increment: paragraph;
  }

  .paper :global(.ProseMirror > p)::before {
    content: counter(paragraph);
    position: absolute;
    inset-inline-start: 0;
    color: var(--color-text-muted);
    font-family: var(--font-ui);
    font-size: var(--font-size-label);
  }
</style>
