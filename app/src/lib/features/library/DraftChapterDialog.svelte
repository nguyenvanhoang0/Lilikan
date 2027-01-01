<!-- Hộp «Tạo Chương từ …» (phiếu P-B60; A21 mục 3) cho bản thảo đã thuộc Truyện. -->
<script lang="ts" module>
  function rangeText(first: number, last: number): string {
    return first === last ? String(first) : `${first}–${last}`;
  }
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import {
    draftName,
    previewNumber,
    turnFor,
    volumeFull,
    volumeShort,
    type DraftGate,
    type DraftPromoted,
    type DraftRef,
    type WriteOutcome,
    type WriteTurn,
  } from "./draft-moves";
  import DraftSteps from "./DraftSteps.svelte";
  import type { LibraryAdapter, StoryDetails } from "./library-adapter";

  interface Props {
    library: LibraryAdapter;
    draft: DraftRef;
    gate: DraftGate;
    // `null` là đã Hủy; `uncertain` là lệnh đã gửi mà không có kết quả, có thể đã tạo xong nên trang cần đọc lại.
    onclosed: (promoted: DraftPromoted | null, uncertain: boolean) => void;
  }

  interface Snapshot {
    readonly title: string;
    // Quyển đang chứa bản thảo.
    readonly home: VolumeId | null;
    readonly story: StoryDetails;
    readonly chapters: readonly Chapter[];
    readonly first_chapter_no: number;
  }

  const props: Props = $props();
  // Cố định cho cả đời hộp: lượt ghi có thể kết thúc sau khi hộp bị gỡ.
  const { library, draft, gate } = untrack(() => ({ ...props }));

  // Bản tác giả đang xem; chỉ thay khi bấm «Xem trước lại».
  let seen = $state.raw<Snapshot | null>(null);
  let volumeId = $state<VolumeId | null>(null);
  let afterId = $state<ChapterId | null>(null);
  // Bản thảo đã thành Chương hoặc đã rời Truyện.
  let gone = $state(false);
  let loading = $state(true);
  let loadError = $state.raw<unknown>(null);
  let latest: Snapshot | null = null;
  let turn: WriteTurn | null = null;
  let promoted: DraftPromoted | null = null;
  let uncertain = false;

  const name = $derived(draftName(seen?.title ?? draft.title));
  const volumes = $derived(seen?.story.volumes ?? []);
  const number = $derived(
    previewNumber(
      volumes,
      seen?.chapters ?? [],
      { volume_id: volumeId, after_chapter_id: afterId },
      seen?.first_chapter_no ?? 1,
    ),
  );

  function chapterName({ title, chapter_no }: Chapter): string {
    return t("library.promote.chapter", {
      number:
        chapter_no === null
          ? t("library.chapter.unnumbered")
          : t("library.chapter.number", { number: chapter_no }),
      title: title || t("library.chapter.untitled"),
    });
  }

  const volumeOptions = $derived([
    ...volumes.map(({ volume_id }) => ({
      value: volume_id,
      label: volumeFull(volumes, volume_id),
    })),
    { value: "", label: t("library.story.outside_volume") },
  ]);
  const endLabel = $derived(
    volumeId === null
      ? t("library.promote.end_outside")
      : t("library.promote.end_volume", {
          volume: volumeShort(volumes, volumeId),
        }),
  );
  const placeOptions = $derived([
    { value: "", label: endLabel },
    ...(seen?.chapters ?? [])
      .filter((item) => item.volume_id === volumeId)
      .map((item) => ({
        value: item.chapter_id,
        label: t("library.promote.after", { chapter: chapterName(item) }),
      })),
  ]);
  // Câu của A21 ở bước xem trước: nêu Quyển và Chương đứng ngay trước.
  const placeLabel = $derived.by(() => {
    const here = (seen?.chapters ?? []).filter(
      (item) => item.volume_id === volumeId,
    );
    const volume =
      volumeId === null
        ? t("library.story.outside_volume")
        : volumeShort(volumes, volumeId);
    const chosen = here.find((item) => item.chapter_id === afterId);
    if (chosen)
      return t("library.promote.place_after", {
        volume,
        chapter: chapterName(chosen),
      });
    const last = here.at(-1);
    if (volumeId === null || !last) return endLabel;
    return t("library.promote.place_end", {
      volume,
      chapter:
        last.chapter_no === null
          ? chapterName(last)
          : t("library.chapter.number", { number: last.chapter_no }),
    });
  });

  async function read(): Promise<Snapshot | null> {
    const place = await library.findDoc(draft.target);
    if (place?.kind !== "draft" || place.story_id === null) return null;
    const [story, { chapters, first_chapter_no }] = await Promise.all([
      library.getStory(place.story_id),
      library.listChapters(place.story_id, { kind: "story" }),
    ]);
    return {
      title: place.title,
      home: place.volume_id,
      story,
      chapters,
      first_chapter_no,
    };
  }

  // Những gì quyết định số Chương và chữ ở bước xem trước.
  function imprint({ story, chapters, first_chapter_no }: Snapshot): string {
    return JSON.stringify([
      first_chapter_no,
      story.volumes.map((item) => [item.volume_id, item.title]),
      chapters.map((item) => [
        item.chapter_id,
        item.volume_id,
        item.title,
        item.chapter_no,
      ]),
    ]);
  }

  async function load(): Promise<void> {
    loading = true;
    loadError = null;
    try {
      seen = await read();
      gone = seen === null;
      volumeId = seen?.home ?? null;
    } catch (received) {
      loadError = received;
    } finally {
      loading = false;
    }
  }
  void load();

  function refresh(): void {
    gone = latest === null;
    if (latest === null) return;
    seen = latest;
    if (!latest.story.volumes.some((item) => item.volume_id === volumeId))
      volumeId = null;
    if (
      !latest.chapters.some(
        (item) => item.chapter_id === afterId && item.volume_id === volumeId,
      )
    )
      afterId = null;
  }

  async function write(): Promise<WriteOutcome> {
    const shown = seen;
    if (shown === null) return "stale";
    const place = { volume_id: volumeId, after_chapter_id: afterId };
    const current = (turn = turnFor(turn, place));
    const next = number.number;
    if (!(await gate.enter())) return "unsaved";
    let written = false;
    try {
      const fresh = await read();
      // Lượt trước có thể đã tạo xong mà mất kết quả: gửi lại cùng `op_id` để lõi trả kết quả đó.
      const replay = current.sent && fresh === null;
      if (!replay && (!fresh || imprint(fresh) !== imprint(shown))) {
        latest = fresh;
        return "stale";
      }
      current.sent = true;
      uncertain = true;
      const chapter_id = await library.draftToChapter(
        current.opId,
        draft.target,
        place,
      );
      written = true;
      uncertain = false;
      promoted = {
        chapter_id,
        title: fresh?.title ?? shown.title,
        number: next,
      };
      return "done";
    } finally {
      if (!written) gate.leave();
    }
  }

  const crumb = $derived.by(() => {
    if (seen === null) return t("library.draft.heading");
    const story = seen.story.story.title || t("library.story.untitled");
    return seen.home === null
      ? t("library.move.where_story", { story })
      : t("library.move.where_volume", {
          story,
          volume: volumeShort(volumes, seen.home),
        });
  });
</script>

<DraftSteps
  title={t("library.promote.title", { draft: name })}
  {crumb}
  firstStep={t("library.move.step_home")}
  primary={t("library.promote.submit")}
  {loading}
  {loadError}
  onreload={() => void load()}
  ready={seen !== null && !gone}
  choice={`${volumeId} ${afterId}`}
  onrefresh={refresh}
  onsubmit={write}
  onclosed={() => props.onclosed(promoted, uncertain)}
>
  {#snippet first()}
    {#if gone}
      {@render left()}
    {:else if seen !== null}
      <p class="lead">{t("library.promote.lead")}</p>
      <div class="field">
        <span>{t("library.volume.title")}</span>
        <Dropdown
          label={t("library.volume.title")}
          options={volumeOptions}
          value={volumeId ?? ""}
          onchange={(value: string) => {
            volumeId = value === "" ? null : (value as VolumeId);
            afterId = null;
          }}
        />
      </div>
      <div class="field">
        <span>{t("library.promote.place")}</span>
        <Dropdown
          label={t("library.promote.place")}
          options={placeOptions}
          value={afterId ?? ""}
          onchange={(value: string) =>
            (afterId = value === "" ? null : (value as ChapterId))}
        />
      </div>
    {/if}
  {/snippet}
  {#snippet preview()}
    {#if gone}
      {@render left()}
    {:else}
      <div class="diff">
        <p>{t("library.promote.place")} <b>{placeLabel}</b></p>
        <p>
          {t("library.move.change", { draft: name })}
          <b>{t("library.chapter.number", { number: number.number })}</b>
        </p>
        <p>
          {number.shifted === null
            ? t("library.promote.shifted_none")
            : t("library.promote.shifted", {
                count: number.shifted.count,
                before: rangeText(number.shifted.first, number.shifted.last),
                after: rangeText(
                  number.shifted.first + 1,
                  number.shifted.last + 1,
                ),
              })}
        </p>
        <p class="note">{t("library.promote.keeps")}</p>
      </div>
    {/if}
  {/snippet}
</DraftSteps>

{#snippet left()}
  <p class="lead" role="status">{t("library.promote.gone")}</p>
{/snippet}
