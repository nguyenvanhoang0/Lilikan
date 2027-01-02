// Quy tắc của tab Timeline (phiếu P-B70): thứ tự danh sách, cách xếp và lọc Arc, đổi dãy Chương thành thành viên.
// Hàm thuần, không đọc bộ mẫu, để phiếu nối lệnh dùng lại.
import type { SceneFields } from "../../workspace/scene-writer";
import type { ViewState } from "../../shell/view-state";
import type { TlArc } from "../../types/gen/TlArc";
import type { TlArcSaveRes } from "../../types/gen/TlArcSaveRes";
import type { TlArcTarget } from "../../types/gen/TlArcTarget";
import type { DocId } from "../../types/gen/DocId";
import type { TlChapter } from "../../types/gen/TlChapter";
import type { TlNarrativeScene } from "../../types/gen/TlNarrativeScene";
import type { TlPlannedScene } from "../../types/gen/TlPlannedScene";
import type { TlSceneMoveStep } from "../../types/gen/TlSceneMoveStep";
import type { TlScenePosition } from "../../types/gen/TlScenePosition";
import type { TlViewGetRes } from "../../types/gen/TlViewGetRes";
import type { VolumeId } from "../../types/gen/VolumeId";

// Chương kèm phần đọc ngoài `tl_view_get`.
export interface BoardChapter extends TlChapter {
  readonly chapter_no: number | null;
  readonly kind_id: string;
  // null khi Chương chưa có Doc để mở.
  readonly doc_id: DocId | null;
  // Cảnh đã có bản văn, theo thứ tự kể (phiếu P-F26).
  readonly scenes: readonly TlNarrativeScene[];
}

// Cảnh đã có bản văn mang thêm số và dấu mất chỗ.
export type BoardScene = TlPlannedScene | TlNarrativeScene;

// Chỗ đang xem lúc rời màn, để quay lại thấy đúng như cũ.
export interface TabPlace {
  readonly arcOpen: boolean;
  readonly arc: string | null;
  readonly volume: string | null;
  readonly mapOpen: boolean;
  // Chiều cao bản đồ lúc rời màn, để giữ sẵn chỗ khi bảng chưa đọc xong.
  readonly mapHeight?: number;
  // Chương hoặc cảnh vừa bấm, và khoảng từ mép trên cửa sổ tới dòng đó.
  readonly row: string;
  readonly top: number;
}

export interface Board extends Omit<TlViewGetRes, "chapters"> {
  chapters: BoardChapter[];
}

export type { SceneFields };

export type GroupKind = "volume" | "outside" | "unallocated";

// Một nhóm liền nhau của danh sách; Quyển bị xen kẽ có nhiều nhóm.
export interface BoardGroup {
  readonly key: string;
  readonly kind: GroupKind;
  readonly volume_id: string | null;
  readonly title: string;
  readonly chapters: readonly BoardChapter[];
  readonly scenes: readonly TlPlannedScene[];
}

export interface ArcMembers {
  readonly chapters: readonly BoardChapter[];
  readonly scenes: readonly BoardScene[];
}

// Một lần lưu Arc: tên, màu và phần thêm, gỡ. Thành viên không nêu tên thì giữ nguyên, kể cả thành viên đang ở Lưu
// trữ hay ở Timeline độc lập khác mà màn này không thấy.
export interface ArcChange {
  // Trống là tạo mới.
  readonly arc_id: string | null;
  readonly title: string;
  readonly color: string | null;
  readonly add: readonly TlArcTarget[];
  readonly remove: readonly TlArcTarget[];
}

// Lựa chọn của hộp «Thuộc Arc» của một cảnh hay một Chương: các Arc được đánh dấu, các Arc lúc mở hộp (để Hoàn tác), và tên Arc mới.
export interface MemberArcs {
  readonly wanted: readonly string[];
  readonly before: readonly string[];
  readonly title: string | null;
}

const collator = new Intl.Collator("vi");

export function hasText(value: string): boolean {
  return value.trim().length > 0;
}

export function canWrite(situation: ViewState): boolean {
  return !["loading", "read_only", "busy", "locked", "off"].includes(situation);
}

// Chương giữ thứ tự kể của lõi. Cảnh dự kiến của một Quyển chỉ đi với nhóm cuối cùng của Quyển đó. Quyển chưa có
// Chương đứng ngay trước nhóm đầu của Quyển kế tiếp đã có Chương, không có Quyển nào như vậy thì ở cuối (phiếu P-G74).
export function boardGroups(board: Board): readonly BoardGroup[] {
  const groups: BoardGroup[] = [];
  const volumes = new Map<string, Board["volumes"][number]>(
    board.volumes.map((volume) => [volume.volume_id, volume]),
  );
  const lastOf = new Map<string, number>();
  board.chapters.forEach(({ volume_id }, index) => {
    if (volume_id !== null) lastOf.set(volume_id, index);
  });

  const planned = ({
    volume_id,
    title,
    planned_scenes,
  }: Board["volumes"][number]): BoardGroup => ({
    key: volume_id,
    kind: "volume",
    volume_id,
    title,
    chapters: [],
    scenes: planned_scenes,
  });
  // Các Quyển chưa có Chương, gom theo Quyển kế tiếp đã có; phần còn lại đứng cuối.
  const waiting = new Map<string, BoardGroup[]>();
  let empty: BoardGroup[] = [];
  for (const volume of board.volumes) {
    if (lastOf.has(volume.volume_id)) {
      waiting.set(volume.volume_id, empty);
      empty = [];
    } else empty.push(planned(volume));
  }

  let start = 0;
  while (start < board.chapters.length) {
    const volumeId = board.chapters[start].volume_id;
    let end = start + 1;
    while (board.chapters[end]?.volume_id === volumeId) end += 1;
    const volume = volumeId === null ? undefined : volumes.get(volumeId);
    if (volumeId !== null) {
      groups.push(...(waiting.get(volumeId) ?? []));
      waiting.delete(volumeId);
    }
    const closes = volumeId !== null && lastOf.get(volumeId) === end - 1;
    groups.push({
      key: board.chapters[start].chapter_id,
      kind: volumeId === null ? "outside" : "volume",
      volume_id: volumeId,
      title: volume?.title ?? "",
      chapters: board.chapters.slice(start, end),
      scenes: closes ? (volume?.planned_scenes ?? []) : [],
    });
    start = end;
  }
  groups.push(...empty);
  if (board.unallocated.length > 0) {
    groups.push({
      key: "unallocated",
      kind: "unallocated",
      volume_id: null,
      title: "",
      chapters: [],
      scenes: board.unallocated,
    });
  }
  return groups;
}

export function hasScenes(board: Board): boolean {
  return (
    board.unallocated.length > 0 ||
    board.volumes.some(({ planned_scenes }) => planned_scenes.length > 0) ||
    board.chapters.some(({ scenes }) => scenes.length > 0)
  );
}

// ---------- xếp lại cảnh dự kiến (phiếu P-F27) ----------

// Cảnh dự kiến của một nơi, theo đúng thứ tự lõi trả; null khi không có Quyển đó.
function scenesAt(
  board: Board,
  volumeId: string | null,
): readonly TlPlannedScene[] | null {
  if (volumeId === null) return board.unallocated;
  return (
    board.volumes.find(({ volume_id }) => volume_id === volumeId)
      ?.planned_scenes ?? null
  );
}

// Chỗ hiện tại của cảnh, viết như một nơi đến: gửi lại chính nó thì cảnh về đúng chỗ này. null khi cảnh không còn
// là cảnh dự kiến.
export function placeOfScene(
  board: Board,
  sceneId: string,
): TlScenePosition | null {
  for (const volume_id of [
    ...board.volumes.map((volume) => volume.volume_id),
    null,
  ]) {
    const scenes = scenesAt(board, volume_id) ?? [];
    const index = scenes.findIndex(({ scene_id }) => scene_id === sceneId);
    if (index >= 0)
      return {
        volume_id,
        before_scene_id: scenes[index + 1]?.scene_id ?? null,
      };
  }
  return null;
}

// Nơi đến của một nấc «Lên», «Xuống». `shown` là các cảnh của nhóm đang hiện, nên khi danh sách đang lọc thì cảnh vẫn
// qua được dòng ngay trên hay dưới nó. null khi đã ở đầu hoặc cuối.
export function stepPosition(
  board: Board,
  sceneId: string,
  step: -1 | 1,
  shown: (scene: TlPlannedScene) => boolean = () => true,
): TlScenePosition | null {
  const here = placeOfScene(board, sceneId);
  if (!here) return null;
  const scenes = scenesAt(board, here.volume_id) ?? [];
  const visible = scenes.filter(
    (scene) => scene.scene_id === sceneId || shown(scene),
  );
  const index = visible.findIndex(({ scene_id }) => scene_id === sceneId);
  const other = visible.at(index + step);
  if (index + step < 0 || !other) return null;
  return {
    volume_id: here.volume_id,
    before_scene_id:
      step === -1
        ? other.scene_id
        : (scenes[scenes.indexOf(other) + 1]?.scene_id ?? null),
  };
}

// Bảng sau khi dời một cảnh, như lõi sẽ trả. null khi cảnh, Quyển hay cảnh mốc không còn ở đó.
export function placeScene(
  board: Board,
  sceneId: string,
  position: TlScenePosition,
): Board | null {
  const from = placeOfScene(board, sceneId);
  const moving = from
    ? scenesAt(board, from.volume_id)?.find(
        ({ scene_id }) => scene_id === sceneId,
      )
    : undefined;
  const target = scenesAt(board, position.volume_id);
  if (!moving || !target) return null;
  const rest = target.filter(({ scene_id }) => scene_id !== sceneId);
  const { before_scene_id } = position;
  const index =
    before_scene_id === null
      ? rest.length
      : rest.findIndex(({ scene_id }) => scene_id === before_scene_id);
  if (index < 0) return null;
  const placed = rest.toSpliced(index, 0, moving);
  const at = (volumeId: string | null, scenes: TlPlannedScene[]) =>
    volumeId === position.volume_id
      ? placed
      : scenes.filter(({ scene_id }) => scene_id !== sceneId);
  return {
    ...board,
    volumes: board.volumes.map((volume) => ({
      ...volume,
      planned_scenes: at(volume.volume_id, volume.planned_scenes),
    })),
    unallocated: at(null, board.unallocated),
  };
}

// ---------- dời nhiều cảnh trong một lượt (phiếu P-F82) ----------

// Chỗ đứng ở nơi đến: đầu, cuối, hoặc ngay sau một cảnh.
export type SceneSpot = "start" | "end" | { readonly after: string };

// Các cảnh dự kiến có thể đứng trước nhóm đang dời ở một nơi.
export function othersAt(
  board: Board,
  volumeId: string | null,
  ids: readonly string[],
): readonly TlPlannedScene[] {
  return (scenesAt(board, volumeId) ?? []).filter(
    ({ scene_id }) => !ids.includes(scene_id),
  );
}

// Các bước đưa những cảnh này tới đứng liền nhau ở một chỗ, giữ thứ tự nhận vào.
export function stepsTo(
  board: Board,
  ids: readonly string[],
  volume_id: VolumeId | null,
  spot: SceneSpot,
): readonly TlSceneMoveStep[] {
  const others = othersAt(board, volume_id, ids);
  const index =
    spot === "start"
      ? 0
      : spot === "end"
        ? others.length
        : others.findIndex(({ scene_id }) => scene_id === spot.after) + 1;
  const before_scene_id = others.at(index)?.scene_id ?? null;
  return ids.map((scene_id) => ({
    scene_id,
    position: { volume_id, before_scene_id },
  }));
}

// Chỗ đang đứng của các cảnh, cùng dạng: gửi lại thì mọi cảnh về đúng chỗ này. null khi có cảnh không còn là cảnh dự kiến.
export function stepsBack(
  board: Board,
  ids: readonly string[],
): readonly TlSceneMoveStep[] | null {
  const moving = new Set(ids);
  const places = [...board.volumes.map(({ volume_id }) => volume_id), null];
  const steps = places.flatMap((volume_id) => {
    const scenes = scenesAt(board, volume_id) ?? [];
    return scenes.flatMap(({ scene_id }, index) =>
      moving.has(scene_id)
        ? [
            {
              scene_id,
              position: {
                volume_id,
                before_scene_id:
                  scenes
                    .slice(index + 1)
                    .find((scene) => !moving.has(scene.scene_id))?.scene_id ??
                  null,
              },
            },
          ]
        : [],
    );
  });
  return steps.length === moving.size ? steps : null;
}

// Bảng sau cả lượt dời, như lõi sẽ trả. Bước không đặt được thì bỏ qua, lượt đọc lại sẽ cho thứ tự thật.
export const placeScenes = (
  board: Board,
  steps: readonly TlSceneMoveStep[],
): Board =>
  steps.reduce(
    (now, { scene_id, position }) => placeScene(now, scene_id, position) ?? now,
    board,
  );

// Các cảnh đã đứng đúng như sau lượt dời.
export function isPlaced(
  board: Board,
  steps: readonly TlSceneMoveStep[],
): boolean {
  const order = (from: Board) =>
    [...from.volumes.map((volume) => volume.planned_scenes), from.unallocated]
      .map((scenes) => scenes.map(({ scene_id }) => scene_id).join())
      .join(";");
  return (
    steps.every(({ scene_id, position }) => {
      const here = placeOfScene(board, scene_id);
      return here !== null && here.volume_id === position.volume_id;
    }) && order(placeScenes(board, steps)) === order(board)
  );
}

// Danh sách chỉ còn thành viên của Arc đang xem, giữ thứ tự kể. Chương không thuộc Arc vẫn hiện khi có cảnh thuộc Arc,
// để biết cảnh nằm đâu.
export function groupsOf(
  groups: readonly BoardGroup[],
  members: ReadonlySet<string>,
): readonly BoardGroup[] {
  return groups
    .map((group) => ({
      ...group,
      chapters: group.chapters
        .map((chapter) => ({
          ...chapter,
          scenes: chapter.scenes.filter(({ scene_id }) =>
            members.has(scene_id),
          ),
        }))
        .filter(
          ({ chapter_id, scenes }) =>
            members.has(chapter_id) || scenes.length > 0,
        ),
      scenes: group.scenes.filter(({ scene_id }) => members.has(scene_id)),
    }))
    .filter(({ chapters, scenes }) => chapters.length + scenes.length > 0);
}

// Các Arc đang dùng mà cảnh hay Chương thuộc về.
export function arcsOfMember(
  board: Board,
  target: TlArcTarget,
): readonly string[] {
  const known = new Set(board.arcs.map(({ arc_id }) => arc_id));
  const id = targetKey(target);
  const member =
    "chapter" in target
      ? board.chapters.find(({ chapter_id }) => chapter_id === id)
      : scenesOf(board).find(({ scene_id }) => scene_id === id);
  return (member?.arc_ids ?? []).filter((arc) => known.has(arc));
}

export function scenesOf(board: Board): readonly BoardScene[] {
  return scenesIn(boardGroups(board));
}

// Các cảnh của những nhóm này, theo thứ tự trên màn.
export function scenesIn(groups: readonly BoardGroup[]): readonly BoardScene[] {
  return groups.flatMap(({ chapters, scenes }) => [
    ...chapters.flatMap((chapter) => chapter.scenes),
    ...scenes,
  ]);
}

// Các cảnh mang một loại, để lọc danh sách.
export function scenesOfType(
  board: Board,
  typeCode: string,
): ReadonlySet<string> {
  return new Set(
    scenesOf(board)
      .filter(({ type_code }) => type_code === typeCode)
      .map(({ scene_id }) => scene_id),
  );
}

export function isWritten(scene: BoardScene): scene is TlNarrativeScene {
  return "number" in scene;
}

// Thành viên đang dùng của Arc, theo chỗ đang hiện trong danh sách. Có `volumeId` thì chỉ lấy phần thuộc Quyển đó.
export function arcMembers(
  board: Board,
  arcId: string,
  volumeId: string | null = null,
): ArcMembers {
  const groups = boardGroups(board).filter(
    (group) => volumeId === null || group.volume_id === volumeId,
  );
  const member = ({ arc_ids }: { arc_ids: readonly string[] }) =>
    arc_ids.includes(arcId);
  return {
    chapters: groups.flatMap(({ chapters }) => chapters.filter(member)),
    scenes: groups.flatMap(({ chapters, scenes }) => [
      ...chapters.flatMap((chapter) => chapter.scenes.filter(member)),
      ...scenes.filter(member),
    ]),
  };
}

// Lõi trả Arc theo ID. Xếp theo chỗ hiện của thành viên đầu tiên trong cả Truyện, rồi theo tên; Arc không có thành
// viên đang dùng ở cuối.
export function sortedArcs(board: Board): readonly TlArc[] {
  const first = new Map<string, number>();
  let place = 0;
  for (const { chapters, scenes } of boardGroups(board)) {
    const rows = [
      ...chapters.flatMap((chapter) => [chapter, ...chapter.scenes]),
      ...scenes,
    ];
    for (const { arc_ids } of rows) {
      for (const id of arc_ids) if (!first.has(id)) first.set(id, place);
      place += 1;
    }
  }
  const placeOf = ({ arc_id }: TlArc) => first.get(arc_id) ?? place;
  return board.arcs.toSorted(
    (a, b) => placeOf(a) - placeOf(b) || collator.compare(a.title, b.title),
  );
}

// Lọc sau khi đã xếp, nên đổi phạm vi không làm danh sách nhảy chỗ.
export function arcsInScope(
  board: Board,
  volumeId: string | null,
): readonly TlArc[] {
  const arcs = sortedArcs(board);
  if (volumeId === null) return arcs;
  return arcs.filter(({ arc_id }) => {
    const { chapters, scenes } = arcMembers(board, arc_id, volumeId);
    return chapters.length + scenes.length > 0;
  });
}

// Dãy Chương từ ô Từ tới ô Đến theo vị trí kể, vì có Chương không số. Bỏ trống một ô thì lấy theo ô kia; bỏ trống cả
// hai là dãy rỗng. Trả null khi Đến đứng trước Từ.
export function chapterRange(
  board: Board,
  from: string,
  to: string,
): readonly BoardChapter[] | null {
  if (!from && !to) return [];
  const indexOf = (id: string) =>
    board.chapters.findIndex(({ chapter_id }) => chapter_id === id);
  const start = indexOf(from || to);
  const end = indexOf(to || from);
  if (start < 0 || end < 0 || end < start) return null;
  return board.chapters.slice(start, end + 1);
}

// Phần thêm và gỡ của một lần lưu. Chương vừa bị gỡ mà nằm trong dãy thêm thì ở lại.
export function memberChange(
  members: ArcMembers,
  removed: ReadonlySet<string>,
  range: readonly BoardChapter[],
): Pick<ArcChange, "add" | "remove"> {
  const current = new Set<string>(
    members.chapters.map(({ chapter_id }) => chapter_id),
  );
  const wanted = new Set<string>(range.map(({ chapter_id }) => chapter_id));
  return {
    add: range
      .filter(({ chapter_id }) => !current.has(chapter_id))
      .map(({ chapter_id }) => ({ chapter: chapter_id })),
    remove: [
      ...members.chapters
        .filter(
          ({ chapter_id }) =>
            removed.has(chapter_id) && !wanted.has(chapter_id),
        )
        .map(({ chapter_id }) => ({ chapter: chapter_id })),
      ...members.scenes
        .filter(({ scene_id }) => removed.has(scene_id))
        .map(({ scene_id }) => ({ scene: scene_id })),
    ],
  };
}

type MemberChange = Pick<ArcChange, "add" | "remove">;

export const targetKey = (target: TlArcTarget): string =>
  "chapter" in target ? target.chapter : target.scene;

const without = (
  targets: readonly TlArcTarget[],
  others: readonly TlArcTarget[],
): TlArcTarget[] => {
  const known = new Set(others.map(targetKey));
  return targets.filter((target) => !known.has(targetKey(target)));
};

// Lõi đã ghi `from` mà tác giả muốn `to`, cả hai tính từ cùng lúc mở hộp: phần còn phải thêm và gỡ (phiếu P-F27, Phần 2).
export function amendMembers(from: MemberChange, to: MemberChange) {
  return {
    add: [...without(to.add, from.add), ...without(from.remove, to.remove)],
    remove: [...without(from.add, to.add), ...without(to.remove, from.remove)],
  } satisfies MemberChange;
}

// Hai lượt nối nhau gộp thành một thay đổi, để Hoàn tác về trước lượt đầu.
export function mergeMembers(
  first: Pick<TlArcSaveRes, "added" | "removed">,
  next: Pick<TlArcSaveRes, "added" | "removed">,
): Pick<TlArcSaveRes, "added" | "removed"> {
  return {
    added: [
      ...without(first.added, next.removed),
      ...without(next.added, first.removed),
    ],
    removed: [
      ...without(first.removed, next.added),
      ...without(next.removed, first.added),
    ],
  };
}

// Dãy số liền mạch để ghi «Chương 12–14»; null khi rời rạc hoặc có Chương không số.
export function numberSpan(
  board: Board,
  chapters: readonly BoardChapter[],
): { readonly first: number; readonly last: number } | null {
  const head = chapters.at(0);
  const tail = chapters.at(-1);
  if (!head || !tail) return null;
  if (chapters.some(({ chapter_no }) => chapter_no === null)) return null;
  const length =
    board.chapters.indexOf(tail) - board.chapters.indexOf(head) + 1;
  if (length !== chapters.length) return null;
  return { first: head.chapter_no ?? 0, last: tail.chapter_no ?? 0 };
}
