<!-- Bài viết của một mục ở cách soạn Bản thảo: `DocEditor` thêm khóa sửa và lề cuộn dưới thanh dính. -->
<script lang="ts">
  import type {
    DocContent,
    DocEditor as Writer,
  } from "../../editor/create-editor";
  import DocEditor from "../../editor/DocEditor.svelte";

  interface Props {
    content?: DocContent;
    label: string;
    lang: string;
    readOnly: boolean;
    onchange: (content: DocContent) => void;
  }

  let { content, label, lang, readOnly, onchange }: Props = $props();

  let host = $state<HTMLDivElement>();
  let writer = $state<{ docEditor(): Writer | null }>();

  $effect(() => {
    const editor = writer?.docEditor()?.editor;
    const view = host?.ownerDocument.defaultView;
    if (!editor || !host || !view) return;
    editor.setEditable(!readOnly, false);
    // ProseMirror tự cuộn tới con trỏ và không biết thanh dính; báo cho nó phần bị che, lấy từ CSS của trang.
    const top = Number.parseFloat(view.getComputedStyle(host).scrollMarginTop);
    const covered = { top, right: 0, bottom: 0, left: 0 };
    editor.view.setProps({ scrollMargin: covered, scrollThreshold: covered });
  });
</script>

<div class="body" bind:this={host}>
  <DocEditor
    bind:this={writer}
    {content}
    {label}
    {lang}
    kind="wiki"
    onChange={(next: DocContent) => onchange(next)}
  />
</div>

<style>
  .body {
    scroll-margin-block-start: var(--bar-offset);
  }

  /* Bài viết thẳng mép trái với trường và mục trong cùng thẻ, không canh giữa như trang Soạn thảo. */
  .body :global(.ProseMirror) {
    margin-inline: 0;
  }

  .body :global(.ProseMirror > :last-child) {
    margin-block-end: 0;
  }
</style>
