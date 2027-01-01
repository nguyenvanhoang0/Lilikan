<!-- Vùng viết một Doc (phiếu P-B04). Thanh công cụ do nơi dùng dựng, gọi lệnh qua docEditor(). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../i18n/translate";
  import { showToast } from "../shell/toast";
  import type { EditMark } from "./activity-marks";
  import { type QuoteStyle } from "./auto-pair";
  import {
    createDocEditor,
    type DocContent,
    type DocEditor,
  } from "./create-editor";
  import {
    DEFAULT_SCENE_BREAK_BACKSPACE,
    type SceneBreakBackspace,
  } from "./extensions";
  import type { LinkChoice, LinkTarget } from "./link";
  import LinkDialog from "./LinkDialog.svelte";
  import { openLink } from "./open-link";

  import { spellcheckOn, typingSettings } from "./typing-settings";

  interface Props {
    content?: DocContent;
    label: string;
    lang: string;
    // Loại bài, để câu báo nội dung của bản mới hơn gọi đúng tên (phiếu P-F88, ca 14).
    kind?: "chapter" | "wiki";
    sceneBreakBackspace?: SceneBreakBackspace;
    // Thiết lập `ed.auto_pair`, `ed.quote_style` (P-F75); vắng thì theo Cài đặt đang chạy (P-E57).
    autoPair?: boolean;
    quoteStyle?: QuoteStyle;
    onChange?: (content: DocContent, marks: EditMark[]) => void;
    // Phần mép trên cửa sổ bị thanh dính che (create-editor.ts).
    topInset?: () => number;
    // Khoảng trống giữ dưới dòng cuối bài (create-editor.ts); vắng thì như ô viết thường.
    endRoom?: () => number;
  }

  let {
    content,
    label,
    kind = "chapter",
    lang,
    sceneBreakBackspace,
    autoPair,
    quoteStyle,
    onChange,
    topInset,
    endRoom,
  }: Props = $props();

  const typing = typingSettings();
  let host: HTMLDivElement;
  let instance = $state<DocEditor | null>(null);
  let foreign = $state(false);
  // Đang mở hộp Liên kết cho phần chữ này.
  let linking = $state.raw<LinkTarget | null>(null);

  // Nơi dùng (thanh công cụ, luồng lưu) lấy editor để gọi lệnh.
  export function docEditor(): DocEditor | null {
    return instance;
  }

  function closeLink(choice: LinkChoice | null): void {
    const target = linking;
    linking = null;
    if (instance === null || target === null) return;
    const { editor, format } = instance;
    if (choice?.href === null) format.removeLink(target);
    else if (choice) format.setLink(target, choice.href, choice.label);
    // Trình duyệt trả focus mà không trả con trỏ: đặt lại theo vùng chọn của bài.
    editor.view.focus();
  }

  onMount(() => {
    // Editor chỉ dựng một lần; đổi nội dung sau đó đi qua docEditor().setContent.
    instance = createDocEditor({
      element: host,
      content,
      label,
      lang,
      spellcheck: spellcheckOn(typing().spellcheck, lang),
      sceneBreakBackspace,
      autoPair: autoPair ?? typing().autoPair,
      quoteStyle: quoteStyle ?? typing().quoteStyle,
      onChange: (next, marks) => onChange?.(next, marks),
      topInset: () => topInset?.() ?? 0,
      endRoom: endRoom && (() => endRoom()),
      onLinkRequest: () => (linking = instance?.format.linkTarget() ?? null),
      onLinkOpen: (href) => {
        openLink(href).catch(() => {
          showToast({ message: t("studio.link.open_failed") });
        });
      },
    });
    foreign = instance.isForeign();
    return () => {
      instance?.destroy();
      instance = null;
    };
  });

  // Đổi nhãn, ngôn ngữ, thiết lập thì cập nhật editor đang mở, không dựng lại (17 §5.2).
  $effect(() => {
    instance?.setLabel(label);
  });
  $effect(() => {
    instance?.setLang(lang);
  });
  $effect(() => {
    instance?.setSpellcheck(spellcheckOn(typing().spellcheck, lang));
  });
  $effect(() => {
    // Prop vắng (cả khi bị bỏ sau lúc dựng) nghĩa là mặc định `select`.
    instance?.setSceneBreakBackspace(
      sceneBreakBackspace ?? DEFAULT_SCENE_BREAK_BACKSPACE,
    );
  });
  $effect(() => {
    instance?.setAutoPair(autoPair ?? typing().autoPair);
  });
  $effect(() => {
    instance?.setQuoteStyle(quoteStyle ?? typing().quoteStyle);
  });
</script>

{#if foreign}
  <p class="foreign" role="status">
    <span>
      {t(
        kind === "wiki"
          ? "studio.editor.newer_version_wiki"
          : "studio.editor.newer_version",
      )}
    </span>
  </p>
{/if}
<div class="doc-editor" bind:this={host}></div>
{#if linking}
  <LinkDialog
    target={linking}
    onclose={(choice: LinkChoice | null) => closeLink(choice)}
  />
{/if}

<style>
  .foreign {
    margin: 0 0 var(--space-4);
  }

  /* Cỡ chữ đặt ở trong: lề cột chữ của trang Soạn thảo tính theo cỡ chữ của bài. */
  .foreign span {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .doc-editor :global(a) {
    color: var(--color-accent);
    cursor: inherit;
    text-decoration: underline;
  }

  .doc-editor {
    font-family: var(--editor-font);
    font-size: var(--editor-font-size);
    line-height: var(--editor-line-height);
    color: var(--color-text);
  }

  .doc-editor :global(.ProseMirror) {
    max-width: var(--writing-measure);
    margin: 0 auto;
    outline: none;
    white-space: pre-wrap;
    word-wrap: break-word;
  }

  .doc-editor :global(.ProseMirror:focus-visible) {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--space-2);
  }

  .doc-editor :global(p) {
    margin: 0 0 var(--space-2);
  }

  /* Đọc như trang sách (A0). Chỉ là kiểu hiện của đoạn nằm trực tiếp trong tài liệu, không vào nội dung. */
  .doc-editor :global(.ProseMirror > p) {
    text-indent: var(--writing-indent);
  }

  .doc-editor :global(h2),
  .doc-editor :global(h3) {
    margin: var(--space-6) 0 var(--space-4);
    font-weight: var(--font-weight-strong);
  }

  /* Chỗ khớp khi tìm (P-B74): chỉ là lớp tô, không vào nội dung. */
  .doc-editor :global(.find-hit) {
    border-radius: var(--border-width);
    background: var(--color-find);
    /* Chừa chỗ cho thanh tìm dính ở mép trên khi cuộn tới; thanh tìm tự đặt chiều cao thật của mình.
       Bài cuộn trong khung nằm dưới dải khung cửa sổ, nên không cộng chiều cao dải vào đây
       (phiếu P-E18).
       Thanh định dạng đứng trên mọi khung, ngoài phần cuộn, nên không che chỗ khớp và không tính ở đây
       (Quyết định TL 28/12, #834). */
    scroll-margin-block: calc(var(--find-bar-height, 0px) + var(--space-4))
      var(--space-4);
  }

  .doc-editor :global(.find-current) {
    background: var(--color-find-current);
    color: var(--color-on-find-current);
    box-shadow: 0 0 0 var(--selected-ring-width) var(--color-warm);
  }

  /* Chế độ tương phản của Windows bỏ màu nền tự đặt: dùng màu hệ thống để chỗ tô còn thấy. */
  @media (forced-colors: active) {
    .doc-editor :global(.find-hit) {
      forced-color-adjust: none;
      background: Mark;
      color: MarkText;
    }

    .doc-editor :global(.find-current) {
      background: Highlight;
      color: HighlightText;
    }
  }

  /* Dấu phân cảnh hiện ba dấu sao như T1; ký hiệu chỉ để trang trí, không vào nội dung. */
  .doc-editor :global(hr) {
    margin: calc(var(--space-3) + var(--space-1) / 2) 0;
    border: 0;
    color: var(--color-warm);
    text-align: center;
  }

  .doc-editor :global(hr)::after {
    content: "✦✦✦";
    letter-spacing: var(--scene-break-tracking);
    /* Bù phần giãn thừa sau dấu cuối để ba dấu vẫn ở giữa. */
    margin-inline-start: var(--scene-break-tracking);
  }

  .doc-editor :global(hr.ProseMirror-selectednode) {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
