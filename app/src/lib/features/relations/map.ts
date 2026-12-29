// Vị trí của mạng quan hệ quanh một hồ sơ (phiếu P-E37, A18 §2): hồ sơ đang mở ở giữa, đầu kia xếp trên các vòng.
import type { ProfileItem, RelationRow } from "./relations";

export const CENTER_RADIUS = 46;
export const NODE_RADIUS = 26;
export const MIN_ZOOM = 0.2;
export const MAX_ZOOM = 2;
export const ZOOM_STEP = 1.25;

const FIRST_RING = 230;
const RING_GAP = 170;
// Chỗ cho một đầu kia trên vòng, đủ chữ của tên và nhãn cạnh.
const SLOT = 170;
const PADDING = 110;

export interface MapNode {
  readonly profile: ProfileItem;
  readonly x: number;
  readonly y: number;
  readonly rows: readonly RelationRow[];
  readonly edge: MapEdge;
}

export interface MapEdge {
  readonly from: Point;
  readonly middle: Point;
  readonly to: Point;
  // Quan hệ khách quan, thái độ của hồ sơ đang mở, thái độ của đầu kia.
  readonly facts: MapLabel | null;
  readonly mine: MapLabel | null;
  readonly theirs: MapLabel | null;
  // Đi tới vòng ngoài vòng đầu.
  readonly far: boolean;
}

export interface Point {
  readonly x: number;
  readonly y: number;
}

export interface MapLabel extends Point {
  readonly text: string;
}

export interface RelationMap {
  readonly size: number;
  readonly nodes: readonly MapNode[];
}

function rings(count: number): { radius: number; size: number }[] {
  const result: { radius: number; size: number }[] = [];
  for (let left = count, radius = FIRST_RING; left > 0; radius += RING_GAP) {
    const size = Math.min(left, Math.floor((2 * Math.PI * radius) / SLOT));
    result.push({ radius, size });
    left -= size;
  }
  return result;
}

export function relationMap(rows: readonly RelationRow[]): RelationMap {
  const groups = new Map<string, RelationRow[]>();
  for (const row of rows) {
    const group = groups.get(row.other.profile_id);
    if (group) group.push(row);
    else groups.set(row.other.profile_id, [row]);
  }
  const layers = rings(groups.size);
  const size = 2 * ((layers.at(-1)?.radius ?? FIRST_RING) + PADDING);
  const center = size / 2;
  const queue = [...groups.values()];
  const nodes = layers.flatMap(({ radius, size: count }, layer) =>
    queue.splice(0, count).flatMap((group, index) => {
      const first = group[0];
      if (!first) return [];
      // Vòng sau lệch nửa chỗ để cạnh dài đi giữa hai đầu kia của vòng trong.
      const turn = (index + (layer % 2) / 2) / count;
      const angle = 2 * Math.PI * turn - Math.PI / 2;
      const along = (distance: number): Point => ({
        x: center + Math.cos(angle) * distance,
        y: center + Math.sin(angle) * distance,
      });
      const label = (
        kept: readonly RelationRow[],
        ratio: number,
      ): MapLabel | null => {
        if (kept.length === 0) return null;
        // Nhãn nằm ở đoạn cuối của cạnh, nên vòng xa không chồng nhãn lên vòng gần.
        const start = Math.max(0, radius - FIRST_RING);
        return {
          ...along(start + (radius - start) * ratio),
          text: kept.map((row) => row.label).join(" · "),
        };
      };
      const attitudes = group.filter(({ type }) => type.half_edge);
      return [
        {
          profile: first.other,
          ...along(radius),
          rows: group,
          edge: {
            far: layer > 0,
            from: along(CENTER_RADIUS),
            middle: along((CENTER_RADIUS + radius - NODE_RADIUS) / 2),
            to: along(radius - NODE_RADIUS),
            facts: label(
              group.filter(({ type }) => !type.half_edge),
              0.6,
            ),
            mine: label(
              attitudes.filter(({ incoming }) => !incoming),
              0.4,
            ),
            theirs: label(
              attitudes.filter(({ incoming }) => incoming),
              0.8,
            ),
          },
        },
      ];
    }),
  );
  return { size, nodes };
}

export function clampZoom(zoom: number): number {
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom));
}
