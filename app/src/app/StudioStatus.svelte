<!-- Thanh trạng thái của Soạn thảo thật (phiếu P-E26): đọc số của Doc ở khung đang sửa, không lấy của khung khác.
     Lượt đọc lỗi thì mục đó vắng, lần lưu, đổi Doc hoặc trở lại cửa sổ kế tiếp đọc lại. -->
<script lang="ts">
  import { tick } from "svelte";
  import VaultFolderRecovery from "../lib/features/settings/VaultFolderRecovery.svelte";
  import type { WritingCommands } from "../lib/bridge/commands";
  import type { BackupScope } from "../lib/bridge/backup-commands";
  import type { ScopeFeatures } from "../lib/bridge/scope-features";
  import { readTodayGoal } from "./today-goal";
  import StatusBar from "../lib/features/resume/StatusBar.svelte";
  import {
    LIVE_STATUS_ITEMS,
    type StatusItemId,
    type StatusValues,
  } from "../lib/features/resume/status";
  import { isVietnamese } from "../lib/editor/typing-settings";
  import { appCommands } from "../lib/bridge/app-commands";
  import { readList } from "../lib/features/review-queue/live-list";
  import { versionName, versionNumber } from "../lib/features/versions/labels";
  import { t } from "../lib/i18n/translate";
  import { paintPart, type Settle } from "../lib/shell/first-paint.svelte";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { StoryId } from "../lib/types/gen/StoryId";
  import type { VerListRes } from "../lib/types/gen/VerListRes";
  import type { DocPaneApi } from "./doc-pane";
  import type { LastBackup, StudioStatusOptions } from "./studio-status";

  interface Props extends StudioStatusOptions {
    commands: WritingCommands;
    features: ScopeFeatures;
    // Khung đang sửa; không khung nào sửa được thì là khung Chính.
    pane: DocPaneApi | undefined;
    // Khung đang xem khi Tập trung: số tiếng theo khung này, trạng thái lưu vẫn theo `pane` (P-E87).
    viewed?: DocPaneApi;
    target: DocTarget | null;
    // `undefined` khi chưa đọc được chỗ của Doc.
    story: StoryId | null | undefined;
    frames: number;
    tabs: number;
    editDoc: string;
    editTab: string;
    mainTab: string;
    readOnly: boolean;
    // Tăng sau mỗi lượt ghi phiên bản: bản chính có thể đổi mà bản đang mở thì không (P-E25).
    versionWrites: number;
    onversions: () => void;
    // Mở cột Kiểm tra (phiếu P-E27).
    onwords: () => void;
    onleave: () => void;
    // Có khi đang Tập trung.
    onexit?: () => void;
  }

  let {
    commands,
    features,
    pane,
    viewed = pane,
    target,
    story,
    frames,
    tabs,
    editDoc,
    editTab,
    mainTab,
    readOnly,
    versionWrites,
    onversions,
    onwords,
    enabled,
    ontoggle,
    chapterLength,
    readBackup,
    backupChanges,
    onreview,
    onbackup,
    recovery,
    vaultFolder,
    onleave,
    onexit,
  }: Props = $props();

  const CLOCK = new Intl.DateTimeFormat("vi", {
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  });
  const DAY = new Intl.DateTimeFormat("vi", {
    day: "2-digit",
    month: "2-digit",
    year: "numeric",
  });

  let versions = $state.raw<VerListRes | null>(null);
  let reviewCount = $state(0);
  let todayGoal = $state<string | null>(null);
  let backup = $state.raw<LastBackup | null>(null);
  // Tăng khi tác giả trở lại cửa sổ: số có thể đã đổi ở nơi khác, hoặc đã sang ngày mới.
  let visit = $state(0);

  const on = $derived(
    new Set(LIVE_STATUS_ITEMS.filter((item) => enabled[item])),
  );
  const opened = $derived(pane?.openedDoc() ?? null);
  const counts = $derived(viewed?.counts() ?? null);
  const savedAt = $derived(pane?.savedAt() ?? null);
  const saveError = $derived(pane?.saveError() ?? null);
  const retryingSince = $derived(pane?.retryingSince() ?? null);
  // Chuỗi, để đối tượng dựng lại mà cùng Doc thì không đọc lại.
  const docKey = $derived(
    target && opened
      ? JSON.stringify([target.context_id, target.doc_id, opened.version_id])
      : null,
  );

  // Mỗi mục có số đọc riêng là một phần trong nhịp hiện đầu của Soạn thảo (phiếu P-E79).
  const settle = {
    versions: paintPart(),
    review: paintPart(),
    today: paintPart(),
    backup: paintPart(),
  };

  // Đọc một số liệu; `apply` chỉ nhận kết quả của lượt mới nhất.
  function load<T>(
    show: Settle,
    read: () => Promise<T>,
    apply: (value: T | null) => void,
  ) {
    let stopped = false;
    void read()
      .catch(() => null)
      .then((value) =>
        show(() => {
          if (!stopped) apply(value);
        }),
      );
    return () => {
      stopped = true;
    };
  }

  $effect(() => {
    void visit;
    // Bản chính tự động theo bản vừa lưu có chữ mới.
    void savedAt;
    void versionWrites;
    const key = docKey;
    if (key === null) {
      versions = null;
      return;
    }
    const [context_id, doc_id] = JSON.parse(key) as [
      DocTarget["context_id"],
      DocTarget["doc_id"],
    ];
    return load(
      settle.versions,
      () => commands.verList({ context_id, doc_id }),
      (value) => (versions = value),
    );
  });

  $effect(() => {
    void visit;
    void savedAt;
    // Cần xử lý là trang của một Truyện: Bản thảo độc lập không có số này. Cùng cách đếm với trang đó, nên loại việc
    // của tính năng đang tắt không tính.
    const scope = story;
    if (!on.has("review_queue") || !scope) {
      reviewCount = 0;
      if (scope !== undefined) settle.review();
      return;
    }
    return load(
      settle.review,
      () =>
        readList(appCommands(), scope, { state: "open", source: "", page: 1 }),
      (value) => (reviewCount = value?.total ?? 0),
    );
  });

  $effect(() => {
    void visit;
    void savedAt;
    const scope = story;
    if (!on.has("today_goal") || scope === undefined) {
      todayGoal = null;
      if (scope !== undefined) settle.today();
      return;
    }
    return load(
      settle.today,
      () => readTodayGoal(commands, features, scope, new Date()),
      (value) => (todayGoal = value),
    );
  });

  // Chuỗi như `docKey`. Bản thảo độc lập là một phạm vi sao lưu riêng.
  const backupKey = $derived.by(() => {
    if (story === undefined || !target) return null;
    const scope: BackupScope = story
      ? { kind: "story", id: story }
      : { kind: "library_item", id: target.doc_id };
    return JSON.stringify(scope);
  });

  $effect(() => {
    void visit;
    void backupChanges;
    const key = backupKey;
    return load(
      settle.backup,
      () => readBackup(key === null ? null : (JSON.parse(key) as BackupScope)),
      (value) => (backup = value),
    );
  });

  let askRecovery = $state(false);
  let bar = $state<HTMLElement>();

  // Mục «tạm dừng» đã mất cùng chỗ giữ focus: trả về vùng viết để chữ gõ tiếp không mất.
  async function leaveRecovery() {
    await tick();
    // Hộp vừa đóng có thể còn giữ focus ở một nút đã ẩn.
    const focused = bar?.ownerDocument.activeElement;
    if (
      !focused ||
      focused === bar?.ownerDocument.body ||
      focused.getClientRects().length === 0
    )
      onleave();
  }

  const version = $derived(
    versions?.versions.find(
      ({ version_id }) => version_id === opened?.version_id,
    ),
  );
  const mainVersion = $derived(
    versions?.versions.find(
      ({ version_id }) => version_id === versions?.main_version_id,
    ),
  );
  const today = $derived.by(() => {
    void visit;
    void savedAt;
    return DAY.format(Date.now());
  });
  const backupAt = $derived(backup?.at ?? null);
  const backupTime = $derived.by(() => {
    if (backupAt === null) return null;
    const day = DAY.format(backupAt);
    const time = day === today ? CLOCK.format(backupAt) : day;
    const note = backup?.note ?? null;
    return note === null
      ? time
      : t("studio.status.backup_with_note", { time, note });
  });
  const values = $derived<StatusValues>({
    writing: counts !== null,
    words: counts?.words ?? 0,
    characters: counts?.characters ?? 0,
    paragraph: counts?.paragraph ?? 0,
    paragraphs: counts?.paragraphs ?? 0,
    version: version ? versionName(version) : "",
    isMainVersion: versions?.main_version_id === opened?.version_id,
    mainVersion: mainVersion ? versionNumber(mainVersion) : "",
    language: "",
    languages: 0,
    reviewCount,
    vietnamese: isVietnamese(opened?.language_tag),
    goal: chapterLength,
    todayGoal,
    ideas: 0,
    sessionMinutes: 0,
    frames,
    tabs,
    editDoc,
    editTab,
    mainTab,
    backupAt: backupTime,
    backupEarlier: backupAt !== null && DAY.format(backupAt) !== today,
  });
</script>

<svelte:window onfocus={() => (visit += 1)} />

<div class="holder" bind:this={bar}>
  <StatusBar
    save={pane?.saveState() ?? "saved"}
    savedAt={savedAt === null ? undefined : CLOCK.format(savedAt)}
    retryingSince={retryingSince === null
      ? undefined
      : CLOCK.format(retryingSince)}
    cause={saveError === null ? undefined : t(`loi.${saveError.code}`)}
    {values}
    enabled={on}
    offered={LIVE_STATUS_ITEMS}
    actions={[
      "words",
      "chapter_goal",
      "review_queue",
      "last_backup",
      "version",
    ]}
    backupError={backup?.failed ?? false}
    backupPaused={backup?.paused ?? false}
    onpaused={recovery
      ? () => {
          // Đang nối lại thì mở thẻ của lượt đó, không hỏi lần nữa.
          if (recovery.run.pending) recovery.run.minimized = false;
          else askRecovery = true;
        }
      : undefined}
    {readOnly}
    ontoggle={(id: StatusItemId) => ontoggle(id)}
    onitem={(id: StatusItemId | "save") => {
      if (id === "review_queue" && story) onreview(story);
      else if (id === "last_backup") onbackup();
      else if (id === "version") onversions();
      else if (id === "words" || id === "chapter_goal") onwords();
    }}
    onretry={() => void pane?.saveAgain()}
    {onbackup}
    {onleave}
    {onexit}
  />
</div>
{#if recovery}
  <VaultFolderRecovery
    sample={recovery.source}
    background={recovery.run}
    folder={vaultFolder}
    bind:ask={askRecovery}
    onclose={() => void leaveRecovery()}
    ondone={onleave}
  />
{/if}

<style>
  .holder {
    display: contents;
  }
</style>
