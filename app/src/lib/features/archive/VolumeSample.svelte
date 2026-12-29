<!-- Nối trang Quyển với kho mẫu (phiếu P-B80). `?volume=` chọn Quyển, `?branch=other` là nhánh khác nhánh chính,
     `?case=stale` làm tác động đổi ngay sau khi hộp đầu tiên mở. Mở, đổi tên, dời thuộc màn khác nên chưa làm gì. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState, withViewState } from "../../shell/view-state";
  import type { ArchiveCommand } from "./archive";
  import { sampleArchive, VOLUME_2 } from "./sample";
  import VolumePage from "./VolumePage.svelte";
  import { volumeView } from "./volume-view";

  let { params, onback }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleArchive(situation, params.get("case")));
  const view = $derived(
    volumeView(store.state, params.get("volume") ?? VOLUME_2),
  );

  function open(id: string, query: URLSearchParams): void {
    const text = query.toString();
    globalThis.location.hash = `#/p/${id}${text ? `?${text}` : ""}`;
  }

  // Giữ tình huống khi sang trang Lưu trữ, vì mỗi tình huống có kho mẫu riêng.
  function openArchive(focusId: string | null): void {
    const query = withViewState(new URLSearchParams(), situation);
    const sampleCase = params.get("case");
    if (sampleCase !== null) query.set("case", sampleCase);
    if (focusId !== null) query.set("focus", focusId);
    open("archive-sample", query);
  }

  function failedChapterId(): string | null {
    const id = view?.chapters.find((item) => item.attached.length === 0)?.id;
    return store.failed(id ? { kind: "archive", id } : null)?.id ?? null;
  }
</script>

{#key params.toString()}
  <VolumePage
    {view}
    {situation}
    mainBranch={params.get("branch") !== "other"}
    failedChapterId={failedChapterId()}
    onrun={(command: ArchiveCommand) => store.run(command)}
    onpreview={() => store.previewOpened()}
    onreopen={() => open("archive-actions", withViewState(params, "normal"))}
    onarchive={openArchive}
    onvolume={(volumeId: string) =>
      open(
        "archive-actions",
        new URLSearchParams([
          ...[...params].filter(([key]) => key !== "volume"),
          ["volume", volumeId],
        ]),
      )}
    {onback}
    onother={() => {}}
  />
{/key}
