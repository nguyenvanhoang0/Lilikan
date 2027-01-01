<!-- Cột Phiên bản của Soạn thảo trên kho thật (phiếu P-E25): phiên bản của Doc ở khung có focus gần nhất. Trạng thái
     nằm ở `LiveVersions`, vì cửa sổ lớn của ray dựng bản thứ hai của cột này. -->
<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { CheckpointInfo } from "../../types/gen/CheckpointInfo";
  import type { ContextId } from "../../types/gen/ContextId";
  import type { PubStoryProgressGetRes } from "../../types/gen/PubStoryProgressGetRes";
  import type { RevisionInfo } from "../../types/gen/RevisionInfo";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { studioContext } from "../../workspace/studio-context";
  import { liveVersions } from "./live-versions.svelte";
  import { publishedVersions, type PublishedVersion } from "./published";
  import VersionsPanel from "./VersionsPanel.svelte";

  // eslint-disable-next-line no-empty-pattern -- Cột không dùng tham số của tuyến.
  let {}: FeatureViewProps = $props();

  const studio = studioContext();
  const book = liveVersions();
  const target = $derived(studio.target);
  const list = $derived(book.listOf(target));
  const error = $derived(book.errorOf(target));

  // Lần đăng của Truyện đang viết. Đọc lỗi thì cột vẫn dùng được, chỉ thiếu dòng «Đã đăng».
  const app = appCommands();
  let progress = $state.raw<{
    readonly context: ContextId;
    readonly read: PubStoryProgressGetRes;
  }>();
  const context = $derived(target.context_id);
  $effect(() => {
    const context_id = context;
    // Mốc dọn hay phiên bản mới thì đọc lại.
    void book.writes;
    let stopped = false;
    void app.pubStoryProgressGet({ context_id }).then(
      (read) => {
        if (!stopped) progress = { context: context_id, read };
      },
      () => undefined,
    );
    return () => {
      stopped = true;
    };
  });
  const published = $derived(
    list && progress?.context === context
      ? publishedVersions(progress.read, target.doc_id, list)
      : undefined,
  );
</script>

{#if error}
  <ErrorState {error} onretry={() => void book.load(target)} />
{/if}
{#if list}
  <VersionsPanel
    {list}
    docTitle={studio.homeOf(target).place?.title ?? ""}
    situation={book.readOnly ? "read_only" : "normal"}
    showNotice={false}
    gone={book.gone}
    source={book.writesTo(target)}
    expanded={book.expanded}
    blocked={book.readOnly || book.canWrite(target)
      ? undefined
      : t(
          book.isBehind(target)
            ? "versions.panel.behind"
            : "versions.panel.elsewhere",
        )}
    writing={book.writing}
    oncreate={(label: string | null, kept?: string | null) =>
      void book.create(target, label, kept)}
    onrename={(versionId: string, label: string | null) =>
      void book.rename(target, versionId, label)}
    onwork={(versionId: string) =>
      void book.write(target, { kind: "set_working", versionId })}
    onsetmain={(versionId: string | null) =>
      void book.write(target, { kind: "set_main", versionId })}
    onopen={(versionId: string) => void book.openVersion(target, versionId)}
    oncompare={(versionId: string) => void book.compare(target, versionId)}
    {published}
    onopenpublished={(versionId: string, mark: PublishedVersion) =>
      void book.openPublished(target, versionId, mark)}
    dayActions={{
      words: book.words,
      count: (revisionId: string) => book.countWords(target, revisionId),
      open: (mark: RevisionInfo, name: string, command: string) =>
        book.openRevision(target, mark, name, command),
    }}
    onopenmark={(mark: CheckpointInfo) => book.openMark(target, mark)}
  />
{:else if !error}
  <LoadingState />
{/if}
