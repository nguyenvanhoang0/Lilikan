<!-- Tên của Doc ở khung Chính, đổi tại chỗ (P-B57). Ô tên bị gỡ khi sang Doc khác vẫn chốt, lúc đó nơi dùng đã trỏ tới
     Doc kế: thành phần giữ Doc lúc dựng, nên nơi dùng dựng lại nó cho mỗi Doc (P-B95). -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { WritingCommands } from "../lib/bridge/commands";
  import { t } from "../lib/i18n/translate";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { LibDocPlaceGetRes } from "../lib/types/gen/LibDocPlaceGetRes";
  import type { OpId } from "../lib/types/gen/OpId";
  import EditableTitle from "../lib/ui/basic/EditableTitle.svelte";

  interface Props {
    commands: WritingCommands;
    target: DocTarget;
    place: LibDocPlaceGetRes;
    // Chữ đứng thay tên bản thảo còn trống.
    standIn: string;
    readOnly: boolean;
    onrenamed: (target: DocTarget, place: LibDocPlaceGetRes) => void;
  }

  let { commands, target, place, standIn, readOnly, onrenamed }: Props =
    $props();

  let renaming = $state(false);
  let field = $state<{ edit(): Promise<void> }>();

  // Như bấm vào tên hay F2 (phiếu P-B96).
  export function edit(): void {
    void field?.edit();
  }

  const own = untrack(() => ({ commands, target, place, onrenamed }));

  // Tên Chương ở Chương, tên Bản thảo ở Doc. Không mở lại Doc: vùng viết và quyền sửa giữ nguyên.
  async function rename(op_id: OpId, title: string) {
    const renamed =
      own.place.kind === "chapter"
        ? await own.commands.libChapterUpdate({
            op_id,
            story_id: own.place.story_id,
            chapter_id: own.place.chapter_id,
            title,
          })
        : await own.commands.edDocRename({ op_id, ...own.target, title });
    own.onrenamed(own.target, { ...own.place, title: renamed.title });
  }
</script>

<div
  class="doc-title"
  class:stand-in={place.kind === "draft" && place.title === "" && !renaming}
>
  <EditableTitle
    bind:this={field}
    id="studio-title"
    size="heading"
    bind:editing={renaming}
    value={place.title}
    untitled={place.kind === "chapter"
      ? t("library.chapter.untitled")
      : standIn}
    {readOnly}
    onsave={rename}
  />
</div>

<style>
  /* Chỉ mang màu cho tên; ô sửa vẫn là mục trực tiếp của hàng đầu trang. */
  .doc-title {
    display: contents;
  }

  .stand-in {
    color: var(--color-text-muted);
  }
</style>
