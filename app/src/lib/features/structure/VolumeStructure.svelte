<!-- Trang Quyển: nhãn, dời Chương và thứ tự kể (phiếu P-B79; A21 mục 1). Màn chỉ nhận dữ liệu và hàm xử lý qua
     props; phiếu nối lệnh thay nguồn, không sửa màn. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import Button from "../../ui/basic/Button.svelte";
  import ChapterPanel from "./ChapterPanel.svelte";
  import { numbersOf, volumeShort } from "./labels";
  import type { StageCommand } from "./stages";
  import type {
    MoveOutcome,
    MoveRequest,
    Structure,
    StructureChapter,
    StructureVolume,
  } from "./structure";

  interface Props {
    structure: Structure;
    // `null`: Truyện chưa có Quyển nào.
    volume: StructureVolume | null;
    situation: ViewState;
    // Đăng kỳ đang bật ở Truyện này.
    pubEnabled: boolean;
    onback: () => void;
    onopen: (id: ChapterId, pane: "main" | "aside") => void;
    // Một hộp vừa mở và đang cho xem vị trí kể.
    onpreview: () => void;
    onmove: (request: MoveRequest) => Promise<MoveOutcome>;
    // Các lệnh của một lượt đổi nhãn, chạy lần lượt.
    onstage: (
      id: ChapterId,
      commands: readonly StageCommand[],
    ) => Promise<void>;
  }

  let {
    structure,
    volume,
    situation,
    pubEnabled,
    onback,
    onopen,
    onpreview,
    onmove,
    onstage,
  }: Props = $props();

  const id = $props.id();
  let heading = $state<HTMLHeadingElement>();

  const readOnly = $derived(
    situation === "read_only" || situation === "locked",
  );
  const numbers = $derived(numbersOf(structure));
  const count = $derived(
    structure.chapters.filter((item) => item.volume_id === volume?.volume_id)
      .length,
  );
</script>

{#snippet arrow()}
  <svg viewBox="0 0 24 24"><path d="M19 12H5M11 6l-6 6 6 6" /></svg>
{/snippet}

<article>
  <span class="back">
    <Button label={structure.story_title} icon={arrow} onclick={onback} />
  </span>
  {#if volume}
    <header>
      <p class="kicker">
        {t("structure.page.volume_of", {
          volume: volumeShort(structure, volume.volume_id),
          story: structure.story_title,
        })}
      </p>
      <h1>{volume.title || t("structure.volume.untitled")}</h1>
    </header>
    <ViewStateNotice state={situation} />
    <section aria-labelledby={`${id}-chapters`}>
      <h2 id={`${id}-chapters`} tabindex="-1" bind:this={heading}>
        {t("structure.page.chapters")}
        <small>{count}</small>
      </h2>
      <ChapterPanel
        {structure}
        volumeId={volume.volume_id}
        {numbers}
        label={t("structure.page.chapters")}
        empty={t("structure.page.empty")}
        {readOnly}
        {pubEnabled}
        onopen={(chapter: StructureChapter) =>
          onopen(chapter.chapter_id, "main")}
        onopenaside={(chapter: StructureChapter) =>
          onopen(chapter.chapter_id, "aside")}
        {onpreview}
        {onmove}
        {onstage}
        onleft={() => heading?.focus()}
      />
    </section>
  {:else}
    <ViewStateNotice state={situation} />
    <p>{t("structure.first")}</p>
  {/if}
</article>

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .back {
    align-self: flex-start;
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .kicker {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    line-height: var(--line-height-label);
    text-transform: uppercase;
  }

  h1 {
    margin: 0;
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
    overflow-wrap: anywhere;
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  h2:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  h2 small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-regular);
    line-height: var(--line-height-secondary);
  }
</style>
