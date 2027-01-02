<!-- Nối trang Bộ công cụ với hai lệnh `cfg_tools_*` (phiếu P-E04). App thật và bản mẫu dùng chung, chỉ khác nguồn
     lệnh; mọi kết quả lấy từ lệnh, không tính ở đây. -->
<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { newOpId } from "../../bridge/commands";
  import { answered } from "../../bridge/deadline";
  import { t } from "../../i18n/translate";
  import {
    dismissToast,
    showToast,
    type ToastRequest,
  } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import type { CfgToolsGetRes } from "../../types/gen/CfgToolsGetRes";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { ToolsTarget } from "../../types/gen/ToolsTarget";
  import {
    errorCode,
    isUncertain,
    ToolsetChange,
    type ToolsetCommands,
  } from "./change.svelte";
  import type { VolumeOption } from "./labels";
  import {
    isVolume,
    kitAt,
    STORY_SCOPE,
    targetOf,
    type ToolEdit,
    type ToolScope,
  } from "./toolset";
  import ToolsetPage from "./ToolsetPage.svelte";

  interface Props {
    commands: ToolsetCommands;
    // Không có Truyện thì chỉ có «Mặc định cho Truyện mới».
    story: { readonly id: StoryId; readonly title: string } | null;
    volumes: readonly VolumeOption[];
    initialScope: ToolScope;
    situation: ViewState;
    focusModule: string | null;
    fromScene: boolean;
    backTo: string;
    // Công cụ vừa đổi: bỏ mọi tính năng đã nhớ, vì đổi ở Truyện còn ảnh hưởng các Quyển.
    onchanged?: () => void;
    onback: () => void;
  }

  let {
    commands,
    story,
    volumes,
    initialScope,
    situation,
    focusModule,
    fromScene,
    backTo,
    onchanged,
    onback,
  }: Props = $props();

  interface Shown {
    readonly scope: ToolScope;
    readonly tools: CfgToolsGetRes;
    // Cấu hình của Truyện khi đang xem một Quyển, để biết mục nào khác Truyện.
    readonly storyTools: CfgToolsGetRes | null;
  }

  let scope = $state(untrack(() => initialScope));
  let shown = $state.raw<Shown | null>(null);
  let error = $state.raw<unknown>(null);
  let reads = 0;
  let left = false;
  let undoable: ToastRequest | undefined;
  const change = new ToolsetChange(untrack(() => commands));

  const locked = $derived(["read_only", "busy", "locked"].includes(situation));

  // Hoàn tác cũng là một lần ghi nên phải gỡ khi kho chuyển sang chỉ đọc.
  $effect(() => {
    if (undoable && locked) dismissToast(undoable);
  });

  onMount(() => void load());
  onDestroy(() => {
    left = true;
    reads += 1;
  });

  async function load(): Promise<void> {
    const read = ++reads;
    const wanted = scope;
    const get = (at: ToolScope) =>
      answered(
        "cfgToolsGet",
        commands.cfgToolsGet({ target: targetOf(at, story?.id ?? null) }),
      );
    try {
      const [tools, storyTools] = await Promise.all([
        get(wanted),
        isVolume(wanted) ? get(STORY_SCOPE) : null,
      ]);
      if (read !== reads) return;
      shown = { scope: wanted, tools, storyTools };
      error = null;
    } catch (reason) {
      if (read === reads) error = reason;
    }
  }

  function choose(next: ToolScope): void {
    scope = next;
    error = null;
    void load();
  }

  const placeOf = ({ scope, tools }: Shown) => ({
    target: targetOf(scope, story?.id ?? null),
    kit: kitAt(scope, tools.kit),
    stamp: tools.stamp,
  });

  function ask(edit: ToolEdit): void {
    if (shown) change.ask(edit, placeOf(shown));
  }

  async function reload(): Promise<void> {
    await load();
    if (error !== null) change.fail(error);
    else if (shown) await change.preview(placeOf(shown));
  }

  async function apply(title: string): Promise<boolean> {
    const done = await change.apply(async () => {
      onchanged?.();
      await load();
    });
    if (!done) return false;
    // Hộp đóng và trả focus trước khi thông báo hiện, để Hoàn tác xong focus còn chỗ về.
    await tick();
    undoable = offerUndo(title, done.target, done.opId);
    return true;
  }

  function offerUndo(
    title: string,
    target: ToolsTarget,
    opId: OpId,
  ): ToastRequest {
    // Giữ đúng phạm vi và lượt đã áp, kể cả khi tác giả đã đổi Phạm vi hay rời màn.
    const undoId = newOpId();
    const undo = async (): Promise<void> => {
      let message = t("toolset.toast.undone", { title });
      try {
        await answered(
          "cfgToolsChange",
          commands.cfgToolsChange({
            op_id: undoId,
            target,
            stamp: null,
            action: { kind: "undo", op_id: opId },
          }),
        );
      } catch (reason) {
        if (isUncertain(reason) || errorCode(reason) === "db.busy") {
          undoable = showToast({
            message: t("toolset.toast.undo_failed"),
            onundo: () => void undo(),
          });
          return;
        }
        message = refusal(errorCode(reason) ?? "");
      }
      showToast({ message });
      onchanged?.();
      // Màn đã rời thì `load` không còn chỗ hiện.
      if (!left) await load();
    };
    return showToast({
      message: t("toolset.toast.done", { title }),
      onundo: () => void undo(),
    });
  }

  function refusal(code: string): string {
    if (code === "conflict.state") return t("toolset.toast.changed_since");
    return code === "notfound.object"
      ? t("toolset.toast.too_old")
      : t(`loi.${code}`);
  }
</script>

<ToolsetPage
  tools={shown?.tools ?? null}
  storyTools={shown?.storyTools ?? null}
  shownScope={shown?.scope ?? scope}
  {scope}
  storyTitle={story?.title ?? null}
  {volumes}
  {change}
  {situation}
  {error}
  {focusModule}
  {fromScene}
  {backTo}
  onscope={choose}
  onretry={() => void load()}
  onask={ask}
  onreload={reload}
  onapply={apply}
  oncancel={() => {
    if (!change.cancel()) return;
    onchanged?.();
    void load();
  }}
  {onback}
/>
