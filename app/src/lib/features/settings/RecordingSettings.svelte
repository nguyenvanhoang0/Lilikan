<!-- Tab «Hoạt động trên máy này» của nhóm Dữ liệu (phiếu P-F51 phần 2; A22): tắt, bật ghi giờ viết cho cả Thư viện,
     và tắt riêng ở một Truyện, một Quyển. Phần đọc của lõi coi khoảng tắt ở cấp trên phủ mọi cấp dưới, nên ô riêng
     chỉ ghi `false` (tắt) hoặc `null` (theo cấp trên), không bao giờ ghi `true`. -->
<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { CfgLocalTarget } from "../../types/gen/CfgLocalTarget";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import Button from "../../ui/basic/Button.svelte";
  import Switch from "../../ui/basic/Switch.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { TIMED_OUT, withDeadline } from "../../bridge/deadline";
  import { toAppError } from "../../workspace/autosave";

  interface Props {
    // Hàng thiết lập của trang Dữ liệu: tên, mô tả, điều khiển.
    row: Snippet<[string, string, Snippet]>;
    onhelp?: () => void;
  }
  let { row, onhelp }: Props = $props();

  const KEY = "journal.enabled";
  const PAGE = 200;
  const WHOLE = "";
  const app = appCommands();
  const readonly = app.readOnly();

  let library = $state(true);
  let story = $state(true);
  let volume = $state(true);
  let stories = $state.raw<readonly { value: string; label: string }[]>([]);
  let volumes = $state.raw<readonly { value: string; label: string }[]>([]);
  let storyId = $state("");
  let volumeId = $state(WHOLE);
  let ready = $state(false);
  let scopeReady = $state(false);
  let busy = $state(false);
  let failure = $state<{ text: string; retry?: () => void }>();
  let token = 0;

  const message = (error: unknown) => t("loi." + toAppError(error).code);

  async function read(target: CfgLocalTarget | null): Promise<boolean> {
    return (await app.cfgLocalGet({ key: KEY, target })).value !== false;
  }

  async function load() {
    failure = undefined;
    ready = false;
    try {
      library = await read(null);
      const found: { value: string; label: string }[] = [];
      for (;;) {
        const page = await app.libShelfList({
          title_filter: null,
          sort: null,
          offset: found.length,
          limit: PAGE,
        });
        found.push(
          ...page.stories.map((item) => ({
            value: item.story_id,
            label: item.title,
          })),
        );
        if (!page.stories.length || found.length >= page.total_stories) break;
      }
      stories = found;
      ready = true;
    } catch (error) {
      failure = { text: message(error), retry: () => void load() };
      return;
    }
    const first = stories.find(({ value }) => value === storyId) ?? stories[0];
    if (first) await pickStory(first.value);
  }

  // Lõi trả giá trị đang có hiệu lực, đã tính cả cấp trên: cấp trên hay lựa chọn đổi thì đọc lại cả Truyện và Quyển.
  // Lượt đọc cũ về trễ thì bỏ.
  async function readScope() {
    if (!storyId) return;
    const current = ++token;
    const target = { kind: "story", id: storyId as StoryId } as const;
    scopeReady = false;
    try {
      const [ownStory, ownVolume, detail] = await Promise.all([
        read(target),
        volumeId === WHOLE
          ? true
          : read({ kind: "volume", id: volumeId as VolumeId }),
        app.libStoryGet({ story_id: target.id }),
      ]);
      if (current !== token) return;
      story = ownStory;
      volume = ownVolume;
      volumes = detail.volumes.map((item) => ({
        value: item.volume_id,
        label: item.title,
      }));
      scopeReady = true;
    } catch (error) {
      if (current === token)
        failure = { text: message(error), retry: () => void retryScope() };
    }
  }

  async function retryScope() {
    failure = undefined;
    await readScope();
  }

  async function pickStory(id: string) {
    storyId = id;
    volumeId = WHOLE;
    volumes = [];
    await retryScope();
  }

  async function pickVolume(id: string) {
    volumeId = id;
    await retryScope();
  }

  async function send(target: CfgLocalTarget | null, value: boolean | null) {
    const request = { op_id: newOpId(), key: KEY, target, value };
    const attempt = async () => {
      try {
        return (await withDeadline(app.cfgLocalSet(request))) !== TIMED_OUT;
      } catch (error) {
        const { code } = toAppError(error);
        if (code === "op.timeout" || code === "internal.bug") return false;
        throw error;
      }
    };
    // MHT-06: mất phản hồi thì gửi lại cùng yêu cầu, cùng op_id.
    if (!(await attempt()) && !(await attempt()))
      throw new Error("setting not confirmed");
  }

  // Công tắc đã đổi hình; lỗi thì đọc lại giá trị đang có trong kho, vì lượt mất phản hồi có thể đã ghi.
  async function save(
    target: CfgLocalTarget | null,
    value: boolean | null,
    apply: (value: boolean) => void,
    before: boolean,
  ) {
    busy = true;
    failure = undefined;
    try {
      await send(target, value);
    } catch (error) {
      apply(await read(target).catch(() => before));
      failure = { text: message(error) };
    } finally {
      busy = false;
    }
  }

  // Lượt ghi lỗi cũng đọc lại, vì có thể đã vào kho; câu lỗi của lượt ghi vẫn đứng.
  async function setLibrary(on: boolean) {
    await save(null, on, (value) => (library = value), !on);
    await readScope();
  }

  async function setScope(on: boolean) {
    const value = on ? null : false;
    if (volumeId === WHOLE) {
      await save(
        { kind: "story", id: storyId as StoryId },
        value,
        (next) => (story = next),
        !on,
      );
    } else
      await save(
        { kind: "volume", id: volumeId as VolumeId },
        value,
        (next) => (volume = next),
        !on,
      );
  }

  // Cấp trên đang tắt thì ô riêng mờ, kèm lý do (ca 3b).
  const blocked = $derived(
    !library
      ? t("settings.recording.library_first")
      : volumeId !== WHOLE && !story
        ? t("settings.recording.story_first")
        : undefined,
  );

  onMount(() => void load());
</script>

<section class="recording" aria-label={t("settings.recording.title")}>
  {#if readonly}<p role="status">{t("loi.vault.read_only")}</p>{/if}
  {#if failure}
    <div class="failure" role="alert">
      <span>{failure.text}</span>
      {#if failure.retry}
        <Button label={t("settings.recording.retry")} onclick={failure.retry} />
      {/if}
    </div>
  {/if}
  {#snippet librarySwitch()}
    <Switch
      label={t("settings.recording.library")}
      hideLabel
      bind:checked={library}
      disabled={readonly || busy || !ready}
      onchange={(on: boolean) => void setLibrary(on)}
    />
  {/snippet}
  {@render row(
    t("settings.recording.library"),
    t("settings.recording.library_description"),
    librarySwitch,
  )}
  <p class="note">
    {t("settings.recording.privacy")}
    {#if onhelp}
      <Button label={t("settings.recording.help")} onclick={onhelp} />
    {/if}
  </p>
  {#if stories.length}
    {#snippet scopeSwitch()}
      <Switch
        label={t("settings.recording.scope")}
        hideLabel
        bind:checked={
          () => !blocked && (volumeId === WHOLE ? story : volume),
          (on: boolean) => {
            if (volumeId === WHOLE) story = on;
            else volume = on;
          }
        }
        disabled={readonly || busy || !ready || !scopeReady || !!blocked}
        onchange={(on: boolean) => void setScope(on)}
      />
    {/snippet}
    <div class="scope">
      <Dropdown
        label={t("settings.recording.story")}
        options={stories}
        value={storyId}
        disabled={busy}
        onchange={(id: string) => void pickStory(id)}
      />
      {#if volumes.length}
        <Dropdown
          label={t("settings.recording.volume")}
          options={[
            { value: WHOLE, label: t("settings.recording.whole_story") },
            ...volumes,
          ]}
          value={volumeId}
          disabled={busy}
          onchange={(id: string) => void pickVolume(id)}
        />
      {/if}
    </div>
    {@render row(
      t("settings.recording.scope"),
      blocked ?? t("settings.recording.scope_description"),
      scopeSwitch,
    )}
  {/if}
</section>

<style>
  .recording {
    max-inline-size: calc(13 * var(--space-8) + 2 * var(--space-6));
    margin-block-start: var(--space-4);
  }

  .failure,
  .scope {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .scope {
    margin-block-start: var(--space-5);
  }

  .note {
    margin: var(--space-2) 0 0 calc(var(--space-3) + var(--space-1) / 2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
