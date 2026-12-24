<!-- Bảng lệnh và Mở nhanh trên một trang viết mẫu (phiếu P-B83), xem ở `#/p/command-palette`. Hai phím chỉ gắn
     ở đây; phiếu nối lệnh gắn vào Soạn thảo thật. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { featureViews, type FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import CommandPalette from "./CommandPalette.svelte";
  import {
    availableCommands,
    COMMANDS,
    viewCommands,
    type PaletteCommand,
  } from "./commands";
  import { chapterLabel, labelCommand } from "./labels";
  import type { PaletteItem, PaletteMode } from "./palette";
  import { sampleSource } from "./sample";
  import {
    restoreSelection,
    saveSelection,
    type SavedSelection,
  } from "./selection";

  let { params }: FeatureViewProps = $props();

  const LINES = [
    "Hạnh gấp lá thư lại. Bên kia cầu, đèn chài đã sáng.",
    "Ông Sáu không nói gì, chỉ chống sào cho con đò lùi khỏi bến. Gió chướng thổi ngược, mặt sông gợn từng lớp như vảy cá.",
    "— Mai con qua sớm nghe, cô Hạnh.",
  ];
  const NO_MATCH_QUERY = "đèn kéo quân";
  const OFF_FEATURES = ["tl.lin"];
  // Màn `page` cần tham số trong tuyến nên không mở trống được. Sổ đăng ký chưa ghi điều này.
  const NEEDS_PARAMS = ["wiki-profile", "wiki-usage"];

  const situation = $derived(viewState(params));

  const views = featureViews().filter(
    ({ id }) =>
      id !== "command-palette" &&
      !id.startsWith("demo-") &&
      !NEEDS_PARAMS.includes(id),
  );
  const commands = $derived(
    availableCommands(
      [...COMMANDS, ...viewCommands(views)],
      situation === "off" ? OFF_FEATURES : [],
    ),
  );
  const source = $derived(sampleSource(situation, commands));

  let mode = $state<PaletteMode | null>(null);
  let paper = $state<HTMLElement>();
  // Vùng chọn gần nhất trong trang giấy, để chạy lệnh từ nút ở đầu trang vẫn về đúng chỗ đang viết.
  let lastSelection: SavedSelection | undefined;

  function onselectionchange(): void {
    const current = saveSelection(paper?.ownerDocument.getSelection());
    if (current && paper?.contains(current.range.commonAncestorContainer))
      lastSelection = current;
  }

  function focusPaper(): void {
    // Mở từ trang giấy thì khung đã trả đúng vùng chọn; `selectionchange` tới trễ nên bản lưu ở đây có thể cũ hơn.
    if (!paper || paper.ownerDocument.activeElement === paper) return;
    const saved = lastSelection;
    paper.focus({ preventScroll: true });
    if (saved) restoreSelection(paper.ownerDocument.getSelection(), saved);
  }

  function onkeydown(event: KeyboardEvent): void {
    if (isComposing(event) || event.altKey || event.metaKey) return;
    if (!event.ctrlKey || event.key.toLowerCase() !== "p") return;
    // Ctrl+P của trình duyệt là In trang.
    event.preventDefault();
    if (!event.repeat) mode = event.shiftKey ? "commands" : "quick";
  }

  function report(message: string): void {
    focusPaper();
    showToast({ message });
  }

  function run(command: PaletteCommand): void {
    const { label } = labelCommand(command);
    report(t("command_palette.done.command", { command: label }));
  }

  function open(item: PaletteItem): void {
    switch (item.kind) {
      case "resume":
        return report(
          t("command_palette.done.resume", {
            number: item.chapter.chapter_no,
            version: item.version,
            paragraph: item.paragraph_no,
          }),
        );
      case "chapter":
        return report(
          t("command_palette.done.document", { title: chapterLabel(item) }),
        );
      case "doc":
        return report(
          t("command_palette.done.document", { title: item.title }),
        );
      case "profile":
        return report(t("command_palette.done.profile", { title: item.title }));
      case "tag":
        return report(t("command_palette.done.tag", { title: item.title }));
    }
  }
</script>

<svelte:window {onkeydown} />
<svelte:document {onselectionchange} />

{#snippet opener(target: PaletteMode, shortcut: string)}
  <button
    type="button"
    class="opener"
    aria-haspopup="dialog"
    onclick={() => (mode = target)}
  >
    {t(`command_palette.title.${target}`)}
    <kbd>{shortcut}</kbd>
  </button>
{/snippet}

<div class="sample">
  <ViewStateNotice state={situation} />
  <header>
    <p class="crumb">Mùa gió chướng › Quyển 2 › Chương 12</p>
    <div class="title">
      <h1>Cầu Bến Gió</h1>
      {@render opener("commands", "Ctrl+Shift+P")}
      {@render opener("quick", "Ctrl+P")}
    </div>
  </header>
  <div
    class="paper"
    bind:this={paper}
    contenteditable={situation !== "read_only"}
    role="textbox"
    tabindex="0"
    aria-multiline="true"
    aria-readonly={situation === "read_only"}
    aria-label={t("command_palette.sample.paper")}
    spellcheck="false"
  >
    {#each LINES as line (line)}
      <p>{line}</p>
    {/each}
  </div>
</div>

<!-- Ngoài khối có lề, để khung canh theo cả vùng giữa. -->
{#if mode}
  <CommandPalette
    {mode}
    {source}
    loading={situation === "loading"}
    readOnly={situation === "read_only"}
    initialQuery={situation === "no_match" ? NO_MATCH_QUERY : ""}
    onopen={open}
    onrun={run}
    onclose={() => (mode = null)}
  />
{/if}

<style>
  .sample {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-4) var(--space-6);
  }

  .crumb {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .title {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  h1 {
    flex: 1;
    margin: 0;
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-body) * 2);
    font-weight: var(--font-weight-strong);
    line-height: calc(var(--line-height-body) * 1.6);
  }

  .opener {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .opener:hover {
    background: var(--color-selected);
  }

  .opener:focus-visible,
  .paper:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  kbd {
    color: var(--color-text-muted);
    font: inherit;
    font-size: var(--font-size-label);
  }

  .paper {
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: var(--writing-measure);
    margin-inline: auto;
    padding: var(--space-6);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
    line-height: var(--line-height-writing);
  }

  .paper p {
    margin: 0 0 var(--space-4);
  }
</style>
