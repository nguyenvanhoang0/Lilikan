<!-- Nối cột Phiên bản với phiên bản mẫu (phiếu P-B82), xem ở `#/p/versions-sample` và ở ray công cụ của `#/p/tool-rail`. -->
<script lang="ts" module>
  import { dismissToast, type ToastRequest } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";

  // Thông báo còn nút Hoàn tác. Giữ ở mức mô-đun vì nó sống qua lúc rời màn rồi quay lại.
  let undoable: ToastRequest | undefined;

  // Kho chuyển sang chỉ đọc khi thông báo còn trên màn: Hoàn tác cũng là một lần ghi nên phải gỡ.
  function dropUndo(situation: ViewState): void {
    if (undoable && ["read_only", "busy", "locked"].includes(situation))
      dismissToast(undoable);
  }
</script>

<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import { versionNumber } from "./labels";
  import type { VersionCreation } from "./live-versions.svelte";
  import { rememberRow, takeReturnRow, type OpenedRow } from "./return-focus";
  import {
    compareHref,
    SAMPLE_IMPACT,
    SAMPLE_TITLE,
    sampleVersions,
  } from "./sample";
  import { versionOf, workingVersionId } from "./version-book";
  import VersionsPanel from "./VersionsPanel.svelte";

  let { params }: FeatureViewProps = $props();

  const returnTo = takeReturnRow();
  const situation = $derived(viewState(params));
  const store = $derived(sampleVersions(params));
  const list = $derived(store.book.list);

  $effect(() => store.followCase(params.get("case")));

  $effect(() => dropUndo(situation));

  function creation(): VersionCreation {
    let made: ReturnType<typeof store.create>;
    return {
      send(label) {
        made = store.create(label);
        return Promise.resolve(null);
      },
      closed() {
        if (made)
          showToast({
            message: t("versions.create.done", {
              version: versionNumber(made),
            }),
          });
      },
    };
  }

  function setMain(versionId: string | null): void {
    const target = store;
    if (versionId !== null && !target.reach(versionId)) return;
    // Đọc bản chính cũ lúc đặt, không phải lúc bấm Hoàn tác.
    const { main_auto, main_version_id } = target.book.list;
    const previous = main_auto ? null : main_version_id;
    const version = target.setMain(versionId);
    if (!version) return;
    const working = versionOf(list, workingVersionId(list) ?? "");
    undoable = showToast({
      message: t(
        versionId === null || working !== version
          ? "versions.main.now"
          : "versions.main.done",
        {
          version: versionNumber(working ?? version),
          main: versionNumber(version),
        },
      ),
      onundo: () => {
        const back = target.setMain(previous);
        if (!back) return;
        const stays = previous === null && back.version_id === versionId;
        showToast({
          message: t(stays ? "versions.main.auto" : "versions.main.back", {
            version: versionNumber(back),
          }),
        });
      },
    });
  }

  function go(
    { versionId, command }: OpenedRow,
    target: Readonly<Record<string, string>>,
  ): void {
    rememberRow({ versionId, command });
    globalThis.location.hash = compareHref(params, target);
  }

  function open(versionId: string): void {
    if (store.reach(versionId))
      go({ versionId, command: "open" }, { version: versionId });
  }

  // Bản số nhỏ luôn đứng trước: đổi chỗ hai bản thì Thêm và Bớt đảo nghĩa.
  function compare(versionId: string): void {
    if (!store.reach(versionId)) return;
    const row = versionOf(list, versionId);
    const working = versionOf(list, workingVersionId(list) ?? "");
    if (!row || !working) return;
    const [before, after] =
      row.version_no < working.version_no ? [row, working] : [working, row];
    go(
      { versionId, command: "compare" },
      { before: before.version_id, after: after.version_id },
    );
  }
</script>

<div class="column">
  <VersionsPanel
    {list}
    docTitle={SAMPLE_TITLE}
    {situation}
    impact={SAMPLE_IMPACT}
    gone={store.gone}
    {returnTo}
    oncreate={creation}
    onsetmain={setMain}
    onwork={(versionId: string) => {
      if (store.reach(versionId)) store.setWorking(versionId);
    }}
    onopen={open}
    oncompare={compare}
  />
</div>

<style>
  /* Cột riêng ở `#/p/versions-sample` không có lề; trong ray, lề là của ray. */
  :global([data-feature-frame="tool"]) > .column {
    padding: var(--space-4);
  }
</style>
