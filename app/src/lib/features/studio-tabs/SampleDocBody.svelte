<!-- Thân khung của bản mẫu (phiếu P-B63): bản thảo mẫu với dòng nhỏ và tên trên đầu trang. -->
<script lang="ts">
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../../editor/create-editor";
  import DocEditor from "../../editor/DocEditor.svelte";
  import PaperHead from "./PaperHead.svelte";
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
  <PaperHead kicker={doc.kicker} title={doc.title} />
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
</style>
