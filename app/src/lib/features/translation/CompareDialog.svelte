<!-- Hộp «Đối chiếu bản dịch» (phiếu P-B86; A26 mục 2): chọn bản dịch, hoặc tạo, hoặc đánh dấu một bản thảo.
     Ba bước nằm trong một hộp, nên Esc ở bước nào cũng trả focus về nút đã mở hộp. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SelectableList from "../../ui/basic/SelectableList.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { tabbables } from "../../ui/overlay/keyboard";
  import {
    languageName,
    pointName,
    sameLanguage,
    shortVersionName,
    sourceNote,
    sourcePoints,
    versionName,
    type Comparison,
  } from "./model";

  interface Props {
    comparison: Comparison;
    languages: readonly string[];
    // Bản dịch đang mở ở khung Phụ.
    openedId: string | null;
    readOnly: boolean;
    onclose: () => void;
    onopen: (versionId: string) => void;
    oncreate: (languageTag: string, revisionId: string) => void;
    onlink: (docId: string, revisionId: string) => void;
  }

  let {
    comparison,
    languages,
    openedId,
    readOnly,
    onclose,
    onopen,
    oncreate,
    onlink,
  }: Props = $props();

  type Step = "choose" | "create" | "link";
  let step = $state<Step>("choose");
  let content = $state<HTMLElement>();

  const original = $derived(comparison.original);
  const points = $derived(sourcePoints(original));
  const items = $derived(
    comparison.translations.map((item) => ({
      id: item.version_id,
      label: versionName(item.languageTag, item),
      meta: t("translation.choose.meta", {
        title: item.title,
        status: sourceNote(original, item).text,
      }),
    })),
  );

  // Hộp chỉ dựng khi mở, nên giá trị đầu đọc đúng dữ liệu lúc mở.
  // svelte-ignore state_referenced_locally
  let picked = $state(
    openedId ?? comparison.translations[0]?.version_id ?? null,
  );
  // svelte-ignore state_referenced_locally
  let language = $state(
    languages.find((tag) => !sameLanguage(tag, original.languageTag)) ?? "",
  );
  // svelte-ignore state_referenced_locally
  let revisionId = $state(points[0]?.revision.revisionId ?? "");
  let draftId = $state("");

  const draft = $derived(
    comparison.drafts.find(({ docId }) => docId === draftId),
  );
  const targetLanguage = $derived(
    step === "create" ? language : (draft?.languageTag ?? ""),
  );
  const blocked = $derived(sameLanguage(targetLanguage, original.languageTag));

  const TITLES: Readonly<Record<Step, string>> = {
    choose: "translation.title",
    create: "translation.create.title",
    link: "translation.link.title",
  };

  // Nút vừa bấm biến mất theo bước cũ, nên đưa focus vào ô đầu của bước mới.
  async function goTo(next: Step): Promise<void> {
    step = next;
    await tick();
    if (content) tabbables(content)[0]?.focus();
  }

  function startLink(docId: string): void {
    draftId = docId;
    void goTo("link");
  }

  const languageLabel = (tag: string) =>
    t("translation.language", { name: languageName(tag), tag });

  // Tạo bản dịch thì chọn phiên bản, lấy đầu của nó; đánh dấu bản thảo thì chọn đúng mốc.
  const versionOptions = $derived(
    original.versions
      .flatMap((version) => {
        const tip = version.revisions.at(-1);
        return tip
          ? [
              {
                value: tip.revisionId,
                label: versionName(original.languageTag, version),
              },
            ]
          : [];
      })
      .reverse(),
  );
</script>

<Dialog open title={t(TITLES[step])} size="medium" oncancel={onclose}>
  <div class="content" bind:this={content}>
    {#if step === "choose"}
      {#if items.length > 0}
        <p>
          {t("translation.choose.intro", {
            title: original.title,
            version: shortVersionName(original.languageTag, {
              version_no: original.versions.at(-1)?.version_no ?? 1,
            }),
          })}
        </p>
        <SelectableList
          label={t("translation.choose.list")}
          {items}
          bind:selected={picked}
        />
      {:else}
        <p>{t("translation.choose.empty")}</p>
      {/if}
      {#each comparison.drafts as item (item.docId)}
        <div class="draft">
          <span class="name">
            <span class="title">{item.title}</span>
            <span class="muted">
              {t("translation.choose.unlinked", {
                language: languageName(item.languageTag),
              })}
            </span>
          </span>
          <Button
            label={t("translation.choose.link")}
            disabled={readOnly}
            onclick={() => startLink(item.docId)}
          />
        </div>
      {/each}
    {:else}
      {#if step === "create"}
        <Dropdown
          label={t("translation.create.language")}
          options={languages.map((tag) => ({
            value: tag,
            label: languageLabel(tag),
          }))}
          bind:value={language}
        />
        <Dropdown
          label={t("translation.create.source")}
          options={versionOptions}
          bind:value={revisionId}
        />
      {:else}
        <Dropdown
          label={t("translation.link.draft")}
          options={comparison.drafts.map((item) => ({
            value: item.docId,
            label: t("translation.link.draft_option", {
              title: item.title,
              language: languageName(item.languageTag),
            }),
          }))}
          bind:value={draftId}
        />
        <Dropdown
          label={t("translation.link.source")}
          options={points.map((point) => ({
            value: point.revision.revisionId,
            label: pointName(original.languageTag, point),
          }))}
          bind:value={revisionId}
        />
      {/if}
      <p class="error" role="alert">
        {#if blocked}
          {t("translation.language.same", {
            language: languageName(original.languageTag),
          })}
        {/if}
      </p>
    {/if}
  </div>
  {#snippet footer()}
    <Button label={t("translation.dialog.cancel")} onclick={onclose} />
    {#if step === "choose"}
      <Button
        label={t("translation.choose.create")}
        variant={items.length > 0 ? "secondary" : "primary"}
        disabled={readOnly}
        onclick={() => void goTo("create")}
      />
      {#if items.length > 0}
        <Button
          label={t("translation.choose.open")}
          variant="primary"
          disabled={picked === null}
          onclick={() => picked && onopen(picked)}
        />
      {/if}
    {:else if step === "create"}
      <Button
        label={t("translation.create.confirm")}
        variant="primary"
        disabled={blocked}
        onclick={() => oncreate(language, revisionId)}
      />
    {:else}
      <Button
        label={t("translation.link.confirm")}
        variant="primary"
        disabled={blocked}
        onclick={() => onlink(draftId, revisionId)}
      />
    {/if}
  {/snippet}
</Dialog>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  p {
    margin: 0;
  }

  .error {
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .draft {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
  }

  .name {
    flex: 1;
    min-inline-size: 0;
  }

  .title,
  .muted {
    display: block;
  }

  .muted {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
