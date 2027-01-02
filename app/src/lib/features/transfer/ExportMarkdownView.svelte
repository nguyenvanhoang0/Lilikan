<!-- Nối màn xuất Markdown và gói Truyện với kho đang mở (phiếu P-B97, P-A90): danh sách từ Thư viện, việc nền ở `ExportSession`. -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { AppError } from "../../types/gen/AppError";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { Story } from "../../types/gen/Story";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { VaultExportScope } from "../../types/gen/VaultExportScope";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import ExportMarkdown from "./ExportMarkdown.svelte";
  import { exportSession } from "./export-session";
  import {
    readEntries,
    readStories,
    storyName,
    type StoryEntries,
  } from "./export-source";
  import { packageError } from "./labels";
  import type { ExportForm, ExportRequest, TransferError } from "./transfer";

  let { params, onback }: FeatureViewProps = $props();

  const app = appCommands();
  const session = exportSession(app);
  const work = $derived(session.state);

  let shelf = $state.raw<readonly Story[] | null>(null);
  let shelfError = $state.raw<unknown>(null);
  let entries = $state.raw<StoryEntries | null>(null);
  let entriesError = $state.raw<unknown>(null);
  let entriesRead = 0;

  // Chỉ Truyện đang chọn có Quyển và Chương; Truyện khác đọc khi được chọn.
  const stories = $derived(
    shelf?.map((story) => {
      const read = entries?.storyId === story.story_id ? entries : null;
      return {
        id: story.story_id,
        label: storyName(story),
        volumes: read?.volumes ?? null,
        chapters: read?.chapters ?? null,
        ...(read === null
          ? {}
          : { active: read.chapters.length, archived: read.archived }),
      };
    }),
  );

  // Biểu mẫu đứng sẵn từ lúc mở màn (phiếu P-F78). Chưa có danh sách Truyện thì `situation` là `loading`; đọc lỗi thì
  // kèm lỗi, để câu lỗi và «Thử lại» nằm ở ô Truyện chứ không thay cả màn.
  const listState = $derived({
    stories: stories ?? [],
    initial: initial(stories ?? []),
    situation: stories ? ("normal" as const) : ("loading" as const),
    storiesError: stories ? null : shelfError,
  });

  async function loadStories(): Promise<void> {
    try {
      shelf = await readStories(app);
      // Chỉ bỏ lỗi khi đã đọc được: nút «Thử lại» không biến mất giữa chừng.
      shelfError = null;
    } catch (reason) {
      shelfError = reason;
    }
  }

  async function loadEntries(storyId: string): Promise<void> {
    const read = ++entriesRead;
    entries = null;
    entriesError = null;
    try {
      const found = await readEntries(app, storyId as StoryId);
      if (read === entriesRead) entries = found;
    } catch (reason) {
      if (read === entriesRead) entriesError = reason;
    }
  }

  // Mở lại màn khi còn việc thì hiện đúng lựa chọn của việc đó.
  function initial(list: readonly { id: string }[]) {
    const form = work.job === null ? null : work.form;
    if (form !== null && list.some(({ id }) => id === form.story_id))
      return form;
    return {
      story_id: list[0]?.id ?? "",
      scope: "story",
      entry_id: null,
      include_archived: false,
    } as const;
  }

  function scopeOf({ scope, entry_id }: ExportRequest): VaultExportScope {
    if (scope === "chapter") return { Chapter: entry_id as ChapterId };
    if (scope === "volume") return { Volume: entry_id as VolumeId };
    return "Story";
  }

  function nameOf({ scope, story_id, entry_id }: ExportRequest): string {
    const story = stories?.find(({ id }) => id === story_id);
    if (scope === "story") return story?.label ?? "";
    const list = scope === "volume" ? story?.volumes : story?.chapters;
    const entry = list?.find(({ id }) => id === entry_id);
    return entry?.name ?? entry?.label ?? "";
  }

  function start(form: ExportRequest): void {
    if (entries?.storyId !== form.story_id) return;
    session.start(form, nameOf(form), {
      story_id: entries.storyId as StoryId,
      context_id: entries.contextId,
      scope: scopeOf(form),
      include_archived: form.include_archived,
      directory: form.directory,
    });
  }

  // Bảng lỗi chung viết cho nơi lưu gói; ở màn này chỗ cần chọn lại là thư mục đích.
  function exportError(error: AppError): TransferError {
    const advice = app.backupError(error);
    const packageMessage = work.job?.package ? packageError(error) : null;
    if (packageMessage !== null) return { ...advice, message: packageMessage };
    return advice.message === t("loi.io.unreadable.target_lost")
      ? { ...advice, label: t("settings.backup.choose_other") }
      : advice;
  }

  // `vault.not_found` ở đây là thư mục chứa tệp vừa xuất, không phải thư mục kho.
  function folderMessage(error: AppError): string {
    return error.code === "vault.not_found"
      ? t("loi.io.unreadable.target_lost")
      : app.backupError(error).message;
  }

  void loadStories();
  onDestroy(() => session.leave());
</script>

<!-- Một thành phần cho cả lúc đang tải, lỗi và đọc xong: focus và lựa chọn của tác giả không mất khi danh sách tới.
     «Hủy» luôn bấm được. -->
<ExportMarkdown
  {...listState}
  focusPackage={params.get("focus") === "package"}
  directory={work.directory}
  job={work.job}
  result={work.result}
  mapError={exportError}
  {entriesError}
  onstory={(id: string) => void loadEntries(id)}
  onexport={start}
  onrestart={() => session.retry()}
  onreplace={() => session.replace()}
  onpickdirectory={() => void session.pickDirectory()}
  onpackage={(form: ExportForm) =>
    session.startPackage(
      form,
      stories?.find(({ id }) => id === form.story_id)?.label ?? "",
    )}
  onrechoose={() => session.chooseAgain()}
  onopenfolder={() => void session.showFolder()}
  folderError={work.folderError && folderMessage(work.folderError)}
  oncancel={() => void session.cancel()}
  ondismiss={() => session.dismiss()}
  onretry={() => void loadStories()}
  onback={() => {
    session.finish();
    onback();
  }}
/>
