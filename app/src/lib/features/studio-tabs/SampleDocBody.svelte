<!-- Thân khung của bản mẫu (phiếu P-B63): bản thảo mẫu với dòng nhỏ và tên trên đầu trang. -->
<script lang="ts">
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../../editor/create-editor";
  import DocEditor from "../../editor/DocEditor.svelte";
  import type { SampleDoc } from "./sample";

  interface Props {
    doc: SampleDoc;
    // Nhãn đủ của khung, cũng là nhãn của vùng viết.
    label: string;
    editing: boolean;
    onchange: (content: DocContent) => void;
  }

  let { doc, label, editing, onchange }: Props = $props();

  let host = $state<{ docEditor(): DocEditorApi | null }>();

  // Đổi trên editor đang mở, không dựng lại, nên lịch sử hoàn tác còn nguyên.
  $effect(() => {
    host?.docEditor()?.editor.setEditable(editing, false);
  });
</script>

<div class="paper">
  <p class="kicker">{doc.kicker}</p>
  <h2>{doc.title}</h2>
  <DocEditor
    bind:this={host}
    content={doc.content}
    {label}
    lang={doc.lang}
    onChange={onchange}
  />
</div>

<style>
  .paper {
    max-width: var(--paper-max-width);
    margin: 0 auto;
  }

  .kicker {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--kicker-size);
    letter-spacing: var(--kicker-tracking);
    text-transform: uppercase;
  }

  h2 {
    margin: 0 0 var(--space-4);
    font-family: var(--font-writing);
    font-size: var(--paper-title-size);
    font-weight: var(--paper-title-weight);
    letter-spacing: var(--paper-title-tracking);
    line-height: 1.2;
  }
</style>
