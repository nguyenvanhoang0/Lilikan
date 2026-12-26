<!-- Tên Chương ở một dòng danh sách: liên kết mở Studio, bút và F2 đổi tên tại chỗ (phiếu P-B57, P-E02). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { DocId } from "../../types/gen/DocId";
  import type { OpId } from "../../types/gen/OpId";
  import EditableTitle from "../../ui/basic/EditableTitle.svelte";

  interface Props {
    chapter: Chapter;
    // Địa chỉ Studio của Doc chính của Chương.
    docHref: (docId: DocId) => string;
    readOnly: boolean;
    onrename: (opId: OpId, chapter: Chapter, title: string) => Promise<void>;
  }

  let { chapter, docHref, readOnly, onrename }: Props = $props();
</script>

<EditableTitle
  value={chapter.title}
  untitled={t("library.chapter.untitled")}
  {readOnly}
  onsave={(opId: OpId, title: string) => onrename(opId, chapter, title)}
>
  {#if chapter.doc_id === null}
    <span>{chapter.title || t("library.chapter.untitled")}</span>
  {:else}
    <a href={docHref(chapter.doc_id)}>
      {chapter.title || t("library.chapter.untitled")}
    </a>
  {/if}
</EditableTitle>

<style>
  a {
    color: var(--color-accent);
  }

  a:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
