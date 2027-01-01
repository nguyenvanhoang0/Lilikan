// Vị trí của sơ đồ nhiều tầng: cây gia đình và cây kỹ năng (phiếu P-E64, A18 §3 và §5).
import type { Point } from "./map";

export const NODE_WIDTH = 148;
export const NODE_HEIGHT = 68;
const COLUMN = NODE_WIDTH + 36;
const ROW = NODE_HEIGHT + 104;
const PADDING = 48;
const SWEEPS = 6;
// Anh chị em cùng chỗ mong muốn xếp theo thứ tự đang có, người cưới vào đứng ngay sau vợ chồng của mình; người có vợ chồng ở
// nhà khác thì dạt về phía nhà đó. Các bước này nhỏ hơn nhiều so với một cột nên không đổi thứ tự giữa các nhà.
const ORDER_STEP = 0.01;
const PARTNER_PULL = 10;

export interface LayerNode {
  readonly id: string;
  readonly layer: number;
}

// `down` nối tầng trên với tầng dưới, `side` nối hai nút cùng tầng.
export interface LayerLink {
  readonly id: string;
  readonly from: string;
  readonly to: string;
  readonly kind: "down" | "side";
}

export interface PlacedLink extends LayerLink {
  readonly points: string;
  readonly label: Point;
}

export interface Layout {
  readonly width: number;
  readonly height: number;
  readonly places: ReadonlyMap<string, Point>;
  readonly links: readonly PlacedLink[];
}

function mean(values: readonly number[]): number {
  return values.reduce((sum, value) => sum + value, 0) / values.length;
}

// Xếp một tầng theo chỗ mong muốn, giữ khoảng cách rồi dời cả tầng về gần chỗ mong muốn nhất.
function settle(row: string[], wanted: (id: string) => number): number[] {
  const goals = new Map(row.map((id) => [id, wanted(id)]));
  const goal = (id: string) => goals.get(id) ?? 0;
  row.sort((a, b) => goal(a) - goal(b));
  let last = -Infinity;
  const spots = row.map((id) => (last = Math.max(goal(id), last + COLUMN)));
  const shift = mean(row.map((id, index) => goal(id) - (spots[index] ?? 0)));
  return spots.map((spot) => spot + shift);
}

export function layered(
  nodes: readonly LayerNode[],
  links: readonly LayerLink[],
): Layout {
  const levels = [...new Set(nodes.map(({ layer }) => layer))].sort(
    (a, b) => a - b,
  );
  const rows = levels.map((level) =>
    nodes.filter(({ layer }) => layer === level).map(({ id }) => id),
  );
  const x = new Map<string, number>();
  rows.forEach((row) => row.forEach((id, index) => x.set(id, index * COLUMN)));
  const at = (id: string) => x.get(id) ?? 0;

  const near = (kind: LayerLink["kind"], end: "from" | "to") => {
    const found = new Map<string, string[]>();
    for (const link of links) {
      if (link.kind !== kind) continue;
      const id = link[end];
      const other = end === "from" ? link.to : link.from;
      found.set(id, [...(found.get(id) ?? []), other]);
    }
    return (id: string): readonly string[] => found.get(id) ?? [];
  };
  const above = near("down", "to");
  const below = near("down", "from");
  const partners = [near("side", "from"), near("side", "to")];

  for (let sweep = 0; sweep < SWEEPS; sweep += 1) {
    const down = sweep % 2 === 0;
    const lead = down ? above : below;
    for (const row of down ? rows : [...rows].reverse()) {
      const order = new Map(row.map((id, index) => [id, index * ORDER_STEP]));
      const step = (id: string) => order.get(id) ?? 0;
      const goal = (id: string) => {
        const leaders = lead(id);
        return leaders.length > 0 ? mean(leaders.map(at)) : null;
      };
      const spots = settle(row, (id) => {
        const own = goal(id);
        const partner = partners.flatMap((side) => side(id))[0];
        if (partner === undefined) return (own ?? at(id)) + step(id);
        const theirs = goal(partner);
        if (own === null)
          return (theirs ?? at(partner)) + step(partner) + ORDER_STEP / 2;
        const pull = theirs === null ? 0 : Math.sign(theirs - own);
        return own + step(id) + pull * PARTNER_PULL;
      });
      row.forEach((id, index) => x.set(id, spots[index] ?? 0));
    }
  }

  const left = Math.min(0, ...x.values()) - NODE_WIDTH / 2 - PADDING;
  const right = Math.max(0, ...x.values()) + NODE_WIDTH / 2 + PADDING;
  const places = new Map<string, Point>();
  rows.forEach((row, index) =>
    row.forEach((id) =>
      places.set(id, {
        x: at(id) - left,
        y: PADDING + NODE_HEIGHT / 2 + index * ROW,
      }),
    ),
  );

  return {
    width: right - left,
    height: PADDING * 2 + NODE_HEIGHT + (rows.length - 1) * ROW,
    places,
    links: links.flatMap((link) => {
      const from = places.get(link.from);
      const to = places.get(link.to);
      if (!from || !to) return [];
      if (link.kind === "side") {
        // Đi vòng dưới hai nút nên không khuất sau người đứng giữa.
        const base = Math.max(from.y, to.y) + NODE_HEIGHT / 2;
        const middle = (from.x + to.x) / 2;
        return [
          {
            ...link,
            points: `${from.x},${base} ${from.x},${base + 10} ${to.x},${base + 10} ${to.x},${base}`,
            label: { x: middle, y: base + 22 },
          },
        ];
      }
      // Mỗi cạnh vào nút dưới ở một chỗ riêng để hai nhãn không chồng nhau.
      const siblings = links.filter(
        (item) => item.kind === "down" && item.to === link.to,
      );
      const slot =
        ((siblings.indexOf(link) + 0.5) / siblings.length - 0.5) * NODE_WIDTH;
      const end = { x: to.x + slot, y: to.y - NODE_HEIGHT / 2 };
      const start = from.y + NODE_HEIGHT / 2;
      const turn = end.y - 34;
      return [
        {
          ...link,
          points: `${from.x},${start} ${from.x},${turn} ${end.x},${turn} ${end.x},${end.y}`,
          label: { x: end.x, y: end.y - 14 },
        },
      ];
    }),
  };
}
