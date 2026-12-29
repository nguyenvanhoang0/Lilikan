<!-- Hộp «Đưa … vào Truyện» (phiếu P-B60; A21 mục 3). V0 chỉ có Dời, nên không hiện ô «Cách đưa». -->
<script lang="ts">
  import { untrack } from "svelte";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { LibDocPlaceGetRes } from "../../types/gen/LibDocPlaceGetRes";
  import type { OpId } from "../../types/gen/OpId";
  import type { Story } from "../../types/gen/Story";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Picker from "../../ui/overlay/Picker.svelte";
  import {
    draftName,
    turnFor,
    volumeFull,
    volumeShort,
    type DraftGate,
    type DraftMoved,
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
    // Gọi ngay khi lệnh ghi xong, kể cả khi hộp đã bị gỡ.
    onwritten: (moved: DraftMoved) => void;
    // `moved` trống là đã Hủy; `storyCreated` là đã tạo Truyện trong hộp, Kệ cần đọc lại; `uncertain` là lệnh đã
    // gửi mà không có kết quả, bản thảo có thể đã dời nên danh sách cần đọc lại.
    onclosed: (
      moved: DraftMoved | null,
      storyCreated: boolean,
      uncertain: boolean,
    ) => void;
  }

  const props: Props = $props();
  // Cố định cho cả đời hộp: lượt ghi có thể kết thúc sau khi hộp bị gỡ.
  const { library, draft, gate, onwritten } = untrack(() => ({ ...props }));

  let stories = $state.raw<Story[]>([]);
  let storyId = $state<StoryId | null>(null);
  let volumeId = $state<VolumeId | null>(null);
  // Bản tác giả đang xem; chỉ thay khi đổi Truyện hoặc bấm «Xem trước lại».
  let seen = $state.raw<StoryDetails | null>(null);
  let title = $state(draft.title);
  // Bản thảo không còn ở Thư viện.
  let gone = $state(false);
  let loading = $state(true);
  let loadError = $state.raw<unknown>(null);
  let creating = $state(false);
  let latest: { story: StoryDetails; here: boolean } | null = null;
  let turn: WriteTurn | null = null;
  let storyOp: OpId | null = null;
  let storyCreated = false;
  let uncertain = false;
  let moved: DraftMoved | null = null;

  const name = $derived(draftName(title));
  const storyTitle = (story: Story) =>
    story.title || t("library.story.untitled");
  const volumeOptions = $derived([
    { value: "", label: t("library.move.story_drafts") },
    ...(seen?.volumes ?? []).map(({ volume_id }) => ({
      value: volume_id,
      label: volumeFull(seen?.volumes ?? [], volume_id),
    })),
  ]);

  const independent = (place: LibDocPlaceGetRes | null) =>
    place?.kind === "draft" && place.story_id === null;

  function where({ story, volumes }: StoryDetails): string {
    const values = { story: storyTitle(story) };
    return volumeId === null
      ? t("library.move.where_story", values)
      : t("library.move.where_volume", {
          ...values,
          volume: volumeFull(volumes, volumeId),
        });
  }

  // Những gì bước xem trước nói về nơi nhận.
  function imprint(story: StoryDetails): string {
    const found = story.volumes.some((item) => item.volume_id === volumeId);
    return volumeId !== null && !found ? "" : where(story);
  }

  async function load(): Promise<void> {
    loading = true;
    loadError = null;
    try {
      const [place, all] = await Promise.all([
        library.findDoc(draft.target),
        library.listStories(),
      ]);
      gone = !independent(place);
      if (place) title = place.title;
      stories = all;
      const only = all.length === 1 ? all[0] : undefined;
      if (storyId === null && only) storyId = only.story_id;
      if (storyId !== null) await readStory(storyId);
    } catch (received) {
      loadError = received;
    } finally {
      loading = false;
    }
  }
  void load();

  async function readStory(id: StoryId): Promise<void> {
    const details = await library.getStory(id);
    if (storyId === id) seen = details;
  }

  async function chooseStory(id: StoryId): Promise<void> {
    storyId = id;
    volumeId = null;
    seen = null;
    loadError = null;
    try {
      await readStory(id);
    } catch (received) {
      if (storyId === id) loadError = received;
    }
  }

  async function createStory(): Promise<void> {
    if (creating) return;
    creating = true;
    loadError = null;
    storyOp ??= newOpId();
    try {
      storyId = await library.createStory(storyOp);
      storyOp = null;
      storyCreated = true;
      await load();
    } catch (received) {
      loadError = received;
    } finally {
      creating = false;
    }
  }

  function refresh(): void {
    if (latest === null) return;
    const { story, here } = latest;
    seen = story;
    gone = !here;
    if (!story.volumes.some((item) => item.volume_id === volumeId))
      volumeId = null;
  }

  async function write(): Promise<WriteOutcome> {
    const story = seen;
    if (story === null) return "stale";
    const to = { story_id: story.story.story_id, volume_id: volumeId };
    const current = (turn = turnFor(turn, to));
    if (!(await gate.enter())) return "unsaved";
    let written = false;
    try {
      const [place, fresh] = await Promise.all([
        library.findDoc(draft.target),
        library.getStory(to.story_id),
      ]);
      const here = independent(place);
      // Lượt trước có thể đã dời xong mà mất kết quả: gửi lại cùng `op_id` để lõi trả kết quả đó.
      const replay = current.sent && !here;
      if (!replay && (!here || imprint(fresh) !== imprint(story))) {
        latest = { story: fresh, here };
        return "stale";
      }
      current.sent = true;
      uncertain = true;
      const target = await library.moveDraft(current.opId, draft.target, to);
      written = true;
      uncertain = false;
      moved = {
        target,
        title: place?.title ?? title,
        ...to,
        where: where(fresh),
      };
      onwritten(moved);
      return "done";
    } finally {
      if (!written) gate.leave();
    }
  }
</script>

<DraftSteps
  title={t("library.move.title", { draft: name })}
  crumb={t("library.move.crumb")}
  firstStep={t("library.move.step_home")}
  primary={volumeId === null || seen === null
    ? t("library.move.submit_story")
    : t("library.move.submit_volume", {
        volume: volumeShort(seen.volumes, volumeId),
      })}
  {loading}
  {loadError}
  onreload={() => void load()}
  ready={seen !== null && !gone}
  choice={`${storyId} ${volumeId}`}
  onrefresh={refresh}
  onsubmit={write}
  onclosed={() => props.onclosed(moved, storyCreated, uncertain)}
>
  {#snippet first()}
    {#if gone}
      {@render left()}
    {:else if stories.length === 0}
      <p class="lead">{t("library.move.no_stories")}</p>
      <div>
        <Button
          label={t("library.shelf.new_story")}
          busy={creating}
          onclick={() => void createStory()}
        />
      </div>
    {:else}
      <div class="field">
        <span>{t("library.move.story")}</span>
        <Picker
          label={t("library.move.story")}
          unit={t("library.move.story_unit")}
          groups={[
            {
              title: t("library.move.story"),
              options: stories.map((story) => ({
                value: story.story_id,
                label: storyTitle(story),
              })),
            },
          ]}
          value={storyId ?? ""}
          onchange={(value: string) => void chooseStory(value as StoryId)}
        />
      </div>
      <div class="field">
        <span>{t("library.move.home")}</span>
        <Dropdown
          label={t("library.move.home")}
          options={volumeOptions}
          value={volumeId ?? ""}
          disabled={seen === null}
          onchange={(value: string) =>
            (volumeId = value === "" ? null : (value as VolumeId))}
        />
      </div>
    {/if}
  {/snippet}
  {#snippet preview()}
    {#if gone}
      {@render left()}
    {:else if seen !== null}
      <div class="diff">
        <p>
          {t("library.move.change", { draft: name })}
          <b>{where(seen)}</b>
        </p>
      </div>
      <p class="note">{t("library.move.keeps")}</p>
    {/if}
  {/snippet}
</DraftSteps>

{#snippet left()}
  <p class="lead" role="status">{t("library.move.gone")}</p>
{/snippet}
