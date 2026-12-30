<!-- Bảng lệnh và Mở nhanh của Soạn thảo thật (phiếu P-B96): đọc nguồn mỗi lần mở, chạy lệnh qua `StudioActions`.
     Dựng khi mở, gỡ khi đóng. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import type { FeatureView } from "../../shell/registry";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import { finishTitleEdits } from "../../ui/basic/title-edits";
  import CommandPalette from "./CommandPalette.svelte";
  import type { PaletteCommand } from "./commands";
  import { labelCommand } from "./labels";
  import {
    latestFirst,
    loadQuickSource,
    NO_SOURCE,
    recentCommands,
    rememberCommand,
    targetOf,
    type SourceCommands,
  } from "./live";
  import type {
    PaletteItem,
    PaletteMode,
    PaletteSource,
    ProfileItem,
  } from "./palette";
  import { loadProfiles, NO_PROFILES } from "./profiles";
  import {
    runStudioCommand,
    studioCommands,
    type StudioActions,
    type StudioSituation,
  } from "./studio-commands";

  interface Props {
    mode: PaletteMode;
    commands: SourceCommands;
    // Doc của khung Chính.
    main: DocTarget | null;
    views: readonly FeatureView[];
    situation: StudioSituation;
    readOnly: boolean;
    // Tab có khung sửa được; khung đó có phải khung có focus lúc mở không.
    paneEditable: boolean;
    focusEditable: boolean;
    actions: StudioActions;
    // Mở từ ô trống của vùng khung: chọn bằng Enter cũng mở ở khung phụ (P-E84).
    beside: boolean;
    onopendoc: (target: DocTarget) => void;
    // Chọn dòng Viết tiếp để viết, không phải mở ở khung phụ (phiếu P-E81).
    onresume: (target: DocTarget) => void;
    onopenbeside: (target: DocTarget) => void;
    onopenprofile: (profile: ProfileItem) => void;
    onprofilebeside: (profile: ProfileItem) => void;
    onclose: () => void;
  }

  let {
    mode,
    commands,
    main,
    views,
    situation,
    readOnly,
    paneEditable,
    focusEditable,
    actions,
    beside,
    onopendoc,
    onresume,
    onopenbeside,
    onopenprofile,
    onprofilebeside,
    onclose,
  }: Props = $props();

  let quick = $state.raw(NO_SOURCE);
  let loading = $state(true);
  const app = appCommands();
  let wiki = $state.raw(NO_PROFILES);
  let wikiLoading = $state(true);
  let wikiError = $state.raw<unknown>(null);
  let alive = true;

  const labeled = $derived(studioCommands(views, situation).map(labelCommand));
  const source = $derived<PaletteSource>({
    commands: labeled,
    chapters: quick.chapters,
    docs: quick.docs,
    profiles: wiki.profiles,
    tags: [],
    resume: quick.resume,
    recentDocs: quick.recent.map(({ row }) => row),
    recentRows: latestFirst([...quick.recent, ...recentCommands(labeled)]),
  });

  async function load(): Promise<void> {
    loading = true;
    // Tên vừa gõ chốt khi ô tên mất focus; chờ lưu xong để danh sách có tên mới. Lưu lỗi thì ô tên tự báo.
    await finishTitleEdits();
    const read = await loadQuickSource(commands, main);
    if (!alive) return;
    quick = read;
    loading = false;
  }

  async function loadWiki(): Promise<void> {
    wikiLoading = true;
    wikiError = null;
    try {
      await loadProfiles(app, main, (read) => {
        wiki = read;
        wikiLoading = false;
      });
    } catch (reason) {
      wikiError = reason;
    } finally {
      wikiLoading = false;
    }
  }

  onMount(() => {
    void load();
    void loadWiki();
    return () => (alive = false);
  });

  function run(command: PaletteCommand): void {
    rememberCommand(command.code);
    runStudioCommand(command.code, views, actions);
  }

  function open(
    item: PaletteItem,
    onpick: (target: DocTarget) => void,
    onprofile: (profile: ProfileItem) => void,
  ): void {
    if (item.kind === "profile") onprofile(item);
    else if (item.kind === "resume") onpick(targetOf(item.target));
    else if (item.kind === "chapter" || item.kind === "doc")
      onpick(targetOf(item));
  }

  const openInMain = (item: PaletteItem) =>
    open(item, item.kind === "resume" ? onresume : onopendoc, onopenprofile);
  const openBeside = (item: PaletteItem) =>
    open(item, onopenbeside, onprofilebeside);
</script>

<CommandPalette
  {mode}
  {source}
  {loading}
  {readOnly}
  {paneEditable}
  {focusEditable}
  wiki={{
    loading: wikiLoading,
    error: wikiError,
    off: wiki.off,
    onretry: () => void loadWiki(),
  }}
  error={quick.error}
  onretry={() => void load()}
  onopen={beside ? openBeside : openInMain}
  onopenbeside={beside ? undefined : openBeside}
  onrun={run}
  {onclose}
/>
