<!-- Bộ công cụ trên cấu hình mẫu (phiếu P-B84): `#/p/toolset-sample`, `?scope=volume`, `?scope=new-story`,
     `?focus=<mô-đun>`, `?case=stale`. Cùng màn và cùng phép tính với cầu mẫu, chỉ khác trạng thái đầu. -->
<script lang="ts" module>
  import { newOpId } from "../../bridge/commands";
  import { emptyTools, sampleTools } from "../../bridge/sample-tools";
  import { fail } from "../../bridge/sample-commands";
  import type { ToolsEdit } from "../../types/gen/ToolsEdit";
  import type { ToolsTarget } from "../../types/gen/ToolsTarget";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import type { ToolsetCommands } from "./change.svelte";
  import { SAMPLE_STORY, SAMPLE_VOLUMES } from "./sample";

  // Giữ ở mức mô-đun để rời màn rồi quay lại vẫn còn; tải lại trang thì về như đầu.
  const tools = sampleTools({
    state: emptyTools(),
    persist: () => undefined,
    readOnly: false,
    fail,
    storyOf: ({ kind }) => (kind === "library" ? null : SAMPLE_STORY.id),
    volumesOf: () => SAMPLE_VOLUMES.map(({ id }) => id as VolumeId),
  });
  const story: ToolsTarget = { kind: "story", id: SAMPLE_STORY.id };

  function applyToStory(edit: ToolsEdit): void {
    tools.change({
      op_id: newOpId(),
      target: story,
      stamp: tools.get(story).stamp,
      action: { kind: "apply", edit },
    });
  }
  // Truyện mẫu bắt đầu bằng Viết tự do.
  applyToStory({ kind: "kit", base: "free", packs: [] });

  // Lệnh mẫu ném `AppError`; hàm `async` đổi thành Promise bị từ chối như cầu thật.
  /* eslint-disable @typescript-eslint/require-await */
  const commands: ToolsetCommands = {
    cfgToolsGet: async ({ target }) => tools.get(target),
    cfgToolsChange: async (req) => tools.change(req),
  };
  /* eslint-enable @typescript-eslint/require-await */
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import { NEW_STORY_SCOPE, STORY_SCOPE } from "./toolset";
  import ToolsetScreen from "./ToolsetScreen.svelte";

  let { params, onback }: FeatureViewProps = $props();

  const requested = $derived(params.get("scope"));
  const scope = $derived(
    requested === NEW_STORY_SCOPE
      ? NEW_STORY_SCOPE
      : ((requested === "volume" ? SAMPLE_VOLUMES[0]?.id : undefined) ??
          STORY_SCOPE),
  );
  // Lối «Xem cách bật gắn cảnh…» của cột Timeline là lối duy nhất mở đúng dòng Timeline (A22 §7).
  const fromScene = $derived(params.get("focus") === "m04_tl");
  const backTo = $derived.by(() => {
    if (scope === NEW_STORY_SCOPE) return t("toolset.page.back_settings");
    return fromScene ? t("toolset.page.back_timeline") : SAMPLE_STORY.title;
  });

  // `?case=stale`: nơi khác bật Hành trình viết ở Truyện này ngay trước khi hộp xem trước đầu tiên mở.
  let outside = untrack(() => params.get("case") === "stale");
  const opened: ToolsetCommands = {
    ...commands,
    cfgToolsChange: (req) => {
      if (outside) {
        outside = false;
        applyToStory({ kind: "switch", module: "m08_journey", on: true });
      }
      return commands.cfgToolsChange(req);
    },
  };
</script>

{#key scope}
  <ToolsetScreen
    commands={opened}
    story={scope === NEW_STORY_SCOPE ? null : SAMPLE_STORY}
    volumes={SAMPLE_VOLUMES}
    initialScope={scope}
    situation={viewState(params)}
    focusModule={params.get("focus")}
    {fromScene}
    {backTo}
    {onback}
  />
{/key}
