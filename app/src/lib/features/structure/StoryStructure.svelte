<!-- Trang Truyện: Quyển, Chương ngoài Quyển và Gom vào Quyển (phiếu P-B79; A21 mục 2). -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import Button from "../../ui/basic/Button.svelte";
  import GatherDialog from "./GatherDialog.svelte";
  import {
    chapterLabel,
    chaptersText,
    numbersOf,
    volumeLabel,
    wordsText,
  } from "./labels";
  import { currentStage } from "./stages";
  import type {
    MoveDone,
    MoveOutcome,
    MoveRequest,
    Structure,
  } from "./structure";

  interface Props {
    structure: Structure;
    situation: ViewState;
    volumeHref: (id: VolumeId) => string;
    // Hộp vừa mở và đang cho xem vị trí kể.
    onpreview: () => void;
    onmove: (request: MoveRequest) => Promise<MoveOutcome>;
  }

  let { structure, situation, volumeHref, onpreview, onmove }: Props = $props();

  const id = $props.id();
  let gathering = $state(false);
  let heading = $state<HTMLHeadingElement>();
  let gatherSlot = $state<HTMLSpanElement>();

  const readOnly = $derived(
    situation === "read_only" || situation === "locked",
  );
  const numbers = $derived(numbersOf(structure));
  const outside = $derived(
    structure.chapters.filter((item) => item.volume_id === null),
  );
  const volumes = $derived(
    structure.volumes.map(({ volume_id }) => {
      const chapters = structure.chapters.filter(
        (item) => item.volume_id === volume_id,
      );
      return {
        volume_id,
        label: volumeLabel(structure, volume_id),
        count: chapters.length,
        range: chaptersText(
          structure.kinds,
          chapters.map((chapter) => ({
            chapter,
            number: numbers.get(chapter.chapter_id) ?? null,
          })),
        ),
        words: chapters.reduce((sum, item) => sum + (item.word_count ?? 0), 0),
      };
    }),
  );

  // Hoàn tác vẫn chạy khi đã rời màn, chỉ không còn chỗ để đưa focus tới.
  let mounted = true;
  onMount(() => () => (mounted = false));

  async function open(): Promise<void> {
    gathering = true;
    await tick();
    onpreview();
  }

  // Còn gom tiếp được thì về nút Gom, không thì về tiêu đề khối.
  async function focusBlock(): Promise<void> {
    await tick();
    if (!mounted) return;
    const button = gatherSlot?.querySelector("button");
    if (button && !button.disabled) button.focus();
    else heading?.focus();
  }

  function gathered(
    outcome: MoveDone,
    change: { count: number; volume: string; created: boolean },
  ): void {
    void focusBlock();
    const undo = async () => {
      await outcome.undo();
      showToast({
        message: change.created
          ? t("structure.toast.gather_undone_new", { volume: change.volume })
          : t("structure.toast.gather_undone"),
      });
      await focusBlock();
    };
    showToast({
      message: t("structure.toast.gathered", {
        count: change.count,
        volume: change.volume,
      }),
      onundo: () => void undo(),
    });
  }
</script>

<article>
  <header>
    <h1>{structure.story_title}</h1>
    <p class="muted">
      {t("structure.count.volumes", { count: structure.volumes.length })} ·
      {t("structure.count.chapters", { count: structure.chapters.length })}
    </p>
  </header>
  <ViewStateNotice state={situation} />
  {#if volumes.length === 0}
    <p class="first">{t("structure.first")}</p>
  {:else}
    <ul class="volumes" aria-label={t("structure.page.volumes")}>
      {#each volumes as volume (volume.volume_id)}
        <li>
          <span class="badge" data-volume-icon aria-hidden="true">
            <svg viewBox="0 0 24 24">
              <path
                d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3V4ZM5 17a3 3 0 0 1 3-3h11"
              />
            </svg>
          </span>
          <span class="name">
            <a href={volumeHref(volume.volume_id)}>{volume.label}</a>
            <small>
              {t("structure.count.chapters", { count: volume.count })}
              {#if volume.range}· {volume.range}{/if}
            </small>
          </span>
          <span class="muted">{wordsText(volume.words)}</span>
        </li>
      {/each}
    </ul>
  {/if}
  <section aria-labelledby={`${id}-outside`}>
    <div class="head">
      <h2 id={`${id}-outside`} tabindex="-1" bind:this={heading}>
        {t("structure.volume.outside")}
      </h2>
      <span class="muted">
        {t("structure.page.outside_count", { count: outside.length })}
      </span>
      <span class="gather" bind:this={gatherSlot}>
        <Button
          label={t("structure.page.gather")}
          disabled={readOnly || outside.length === 0}
          onclick={() => void open()}
        />
      </span>
    </div>
    {#if outside.length === 0}
      <p class="muted">{t("structure.page.outside_empty")}</p>
    {:else}
      <ul aria-label={t("structure.volume.outside")}>
        {#each outside as chapter (chapter.chapter_id)}
          <li>
            <span class="name">
              <b>{chapter.title}</b>
              <small>
                {chapterLabel(
                  structure.kinds,
                  chapter,
                  numbers.get(chapter.chapter_id) ?? null,
                )} · {chapter.note} ·
                {t(`structure.stage.${currentStage(chapter)}`)}
              </small>
            </span>
            <span class="muted">{wordsText(chapter.word_count)}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</article>

{#if gathering}
  <GatherDialog
    {structure}
    {onmove}
    onclosed={() => (gathering = false)}
    ondone={gathered}
  />
{/if}

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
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

  h2:focus-visible,
  a:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .muted,
  small {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .first {
    margin: 0;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .volumes {
    border-block-start: var(--border-width) solid var(--color-line);
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    /* A21 `.qrow`, `.orow`: dòng cao ít nhất 46 px. */
    min-block-size: calc(var(--control-height) + var(--space-3));
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  section li:last-child {
    border-block-end: 0;
  }

  /* A21 `.bdg`: ô biểu tượng 30 px. */
  .badge {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: calc(var(--control-height) - var(--space-1) / 2);
    block-size: calc(var(--control-height) - var(--space-1) / 2);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    color: var(--color-text-muted);
  }

  .badge svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .name {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .name a {
    /* Đích bấm cao ít nhất 24 px. */
    display: inline-block;
    min-block-size: var(--space-5);
    color: var(--color-text);
    font-weight: var(--font-weight-medium);
    line-height: var(--space-5);
    text-decoration: none;
  }

  .name a:hover {
    text-decoration: underline;
  }

  .name b,
  .name small {
    display: block;
  }

  .name b {
    font-weight: var(--font-weight-medium);
  }

  /* Khối Chương ngoài Quyển của A21 `.lblk`. */
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .gather {
    margin-inline-start: auto;
  }
</style>
