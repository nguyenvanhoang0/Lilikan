<!-- Bảng lệnh và Mở nhanh của Soạn thảo thật (phiếu P-B96): đọc nguồn mỗi lần mở, chạy lệnh qua `StudioActions`.
     Dựng khi mở, gỡ khi đóng. -->
<script lang="ts">
  import { onMount } from "svelte";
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
  import type { PaletteItem, PaletteMode, PaletteSource } from "./palette";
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
    onopendoc: (target: DocTarget) => void;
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
    onopendoc,
    onclose,
  }: Props = $props();

  let quick = $state.raw(NO_SOURCE);
  let loading = $state(true);
  let alive = true;

  const labeled = $derived(studioCommands(views, situation).map(labelCommand));
  const source = $derived<PaletteSource>({
    commands: labeled,
    chapters: quick.chapters,
    docs: quick.docs,
    profiles: [],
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

  onMount(() => {
    void load();
    return () => (alive = false);
  });

  function run(command: PaletteCommand): void {
    rememberCommand(command.code);
    runStudioCommand(command.code, views, actions);
  }

  function open(item: PaletteItem): void {
    if (item.kind === "resume") onopendoc(targetOf(item.target));
    else if (item.kind === "chapter" || item.kind === "doc")
      onopendoc(targetOf(item));
  }
</script>

<CommandPalette
  {mode}
  {source}
  {loading}
  {readOnly}
  {paneEditable}
  {focusEditable}
  wikiPrefixes={false}
  error={quick.error}
  onretry={() => void load()}
  onopen={open}
  onrun={run}
  {onclose}
/>
