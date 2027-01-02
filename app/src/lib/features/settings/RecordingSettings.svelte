<!-- Tab «Hoạt động trên máy này» của nhóm Dữ liệu (phiếu P-F51 phần 2; A22): tắt, bật ghi giờ viết cho cả Thư viện,
     và tắt riêng ở một Truyện, một Quyển. Phần đọc của lõi coi khoảng tắt ở cấp trên phủ mọi cấp dưới, nên ô riêng
     chỉ ghi `false` (tắt) hoặc `null` (theo cấp trên), không bao giờ ghi `true`.
     Dưới công tắc Thư viện là số phút ngừng tay vẫn tính là đang viết (phiếu P-G98). -->
<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { CfgLocalSetReq } from "../../types/gen/CfgLocalSetReq";
  import type { CfgLocalTarget } from "../../types/gen/CfgLocalTarget";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import Button from "../../ui/basic/Button.svelte";
  import Switch from "../../ui/basic/Switch.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import {
    ACTIVE_GAP_KEY,
    ACTIVE_GAP_MAX,
    ACTIVE_GAP_MIN,
    activeGap,
    parseActiveGap,
    readActiveGap,
    showActiveGap,
  } from "../../workspace/active-gap.svelte";
  import { toAppError } from "../../workspace/autosave";
  import { answered } from "../../workspace/idea-writes";
  import {
    readLocalSetting,
    sendLocalSetting,
  } from "../../workspace/local-setting";

  interface Props {
    // Hàng thiết lập của trang Dữ liệu: tên, mô tả, điều khiển.
    row: Snippet<[string, string, Snippet]>;
    onhelp?: () => void;
  }
  let { row, onhelp }: Props = $props();

  const KEY = "journal.enabled";
  const PAGE = 200;
  const WHOLE = "";
  const NUMBER_MARK = "\u001f";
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
  let gapText = $state(String(activeGap()));
  const gapInvalid = $derived(parseActiveGap(gapText) === null);
  const gapId = $props.id();
  // Câu có ô số ở giữa: chữ trước ô và chữ sau ô.
  const gapSentence = t("settings.recording.gap", {
    count: NUMBER_MARK,
  }).split(NUMBER_MARK);

  const message = (error: unknown) => t("loi." + toAppError(error).code);

  async function read(target: CfgLocalTarget | null): Promise<boolean> {
    return (await readLocalSetting(app, KEY, target)) !== false;
  }

  async function load() {
    failure = undefined;
    ready = false;
    try {
      library = await read(null);
      gapText = String(await readActiveGap(app));
      const found: { value: string; label: string }[] = [];
      for (;;) {
        const page = await answered(
          app.libShelfList({
            title_filter: null,
            sort: null,
            offset: found.length,
            limit: PAGE,
          }),
        );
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
        answered(app.libStoryGet({ story_id: target.id })),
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
      // Câu và nút của lượt ghi vừa lỗi vẫn đứng.
      if (current === token)
        failure = {
          text: failure?.text ?? message(error),
          retry: failure?.retry ?? (() => void retryScope()),
        };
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

  const request = (
    key: string,
    target: CfgLocalTarget | null,
    value: CfgLocalSetReq["value"],
  ): CfgLocalSetReq => ({ op_id: newOpId(), key, target, value });

  // Điều khiển đã đổi hình trước khi ghi. Lỗi hay không có trả lời thì đọc lại giá trị đang có trong kho, vì lượt mất
  // phản hồi có thể đã ghi. `again` gửi lại đúng yêu cầu này, cùng `op_id` (MHT-06).
  async function save<T>(
    sent: CfgLocalSetReq,
    wanted: T,
    before: T,
    reread: () => Promise<T>,
    apply: (value: T) => void,
    again: () => void,
  ) {
    busy = true;
    failure = undefined;
    let text: string | undefined;
    let retry: (() => void) | undefined;
    try {
      if (
        !(await sendLocalSetting(app, sent)) &&
        !(await sendLocalSetting(app, sent))
      ) {
        text = t("settings.recording.unconfirmed");
        retry = again;
      }
    } catch (error) {
      text = message(error);
    }
    const now =
      text === undefined ? wanted : await reread().catch(() => before);
    apply(now);
    // Không rõ kết quả mà kho đã mang đúng giá trị vừa chọn thì lượt đó đã lưu.
    if (text !== undefined && !(retry && now === wanted))
      failure = { text, retry };
    busy = false;
  }

  // Lượt ghi lỗi cũng đọc lại, vì có thể đã vào kho.
  async function setLibrary(on: boolean, sent = request(KEY, null, on)) {
    await save(
      sent,
      on,
      !on,
      () => read(null),
      (value) => (library = value),
      () => void setLibrary(on, sent),
    );
    await readScope();
  }

  async function setScope(on: boolean) {
    const value = on ? null : false;
    if (volumeId === WHOLE)
      await saveScope(
        { kind: "story", id: storyId as StoryId },
        on,
        request(KEY, { kind: "story", id: storyId as StoryId }, value),
        (next) => (story = next),
      );
    else
      await saveScope(
        { kind: "volume", id: volumeId as VolumeId },
        on,
        request(KEY, { kind: "volume", id: volumeId as VolumeId }, value),
        (next) => (volume = next),
      );
  }

  async function saveScope(
    target: CfgLocalTarget,
    on: boolean,
    sent: CfgLocalSetReq,
    apply: (value: boolean) => void,
  ) {
    await save(
      sent,
      on,
      !on,
      () => read(target),
      apply,
      () => void saveScope(target, on, sent, apply),
    );
  }

  async function saveGap(
    minutes: number,
    sent = request(ACTIVE_GAP_KEY, null, minutes),
  ) {
    await save(
      sent,
      minutes,
      activeGap(),
      () => readActiveGap(app),
      (value) => {
        showActiveGap(value);
        gapText = String(value);
      },
      () => void saveGap(minutes, sent),
    );
  }

  // Ghi khi rời ô hoặc nhấn Enter, để gõ «10» không ghi «1» trước.
  function commitGap() {
    const minutes = parseActiveGap(gapText);
    if (minutes === null) return;
    if (minutes === activeGap()) gapText = String(minutes);
    else void saveGap(minutes);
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
  <div class="gap">
    <p class="sentence">
      <span>{gapSentence[0]}</span>
      <input
        type="text"
        inputmode="numeric"
        autocomplete="off"
        aria-label={t("settings.recording.gap_label")}
        aria-invalid={gapInvalid ? true : undefined}
        aria-describedby={`${gapInvalid ? `${gapId}-error ` : ""}${gapId}-note`}
        bind:value={gapText}
        disabled={readonly || busy || !ready || !library}
        onchange={commitGap}
      />
      <span>{gapSentence[1]}</span>
    </p>
    {#if gapInvalid}
      <p id={`${gapId}-error`} class="error">
        {t("settings.recording.gap_invalid", {
          min: ACTIVE_GAP_MIN,
          max: ACTIVE_GAP_MAX,
          count: activeGap(),
        })}
      </p>
    {/if}
    <div id={`${gapId}-note`}>
      {#if ready && !library}<p>{t("settings.recording.gap_off")}</p>{/if}
      <p>{t("settings.recording.gap_from_now")}</p>
      <p>{t("settings.recording.gap_help")}</p>
    </div>
  </div>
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

  .gap {
    margin: var(--space-5) 0 0 calc(var(--space-3) + var(--space-1) / 2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .gap p {
    margin: 0;
  }

  .gap .sentence {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-block-end: var(--space-1);
    color: var(--color-text);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  .gap .error {
    color: var(--color-error);
  }

  .gap input {
    box-sizing: border-box;
    inline-size: var(--space-8);
    min-block-size: var(--control-height);
    padding: 0 var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    text-align: center;
  }

  .gap input[aria-invalid="true"] {
    border-color: var(--color-error);
  }

  .gap input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .gap input:disabled {
    background: var(--color-bg);
    color: var(--color-text-muted);
  }

  .note {
    margin: var(--space-2) 0 0 calc(var(--space-3) + var(--space-1) / 2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
