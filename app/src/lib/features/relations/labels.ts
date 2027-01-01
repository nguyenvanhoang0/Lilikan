// Chữ của mốc, khoảng và câu quan hệ (phiếu P-E37).
import { t } from "../../i18n/translate";
import type { FamilyEdge, Kin } from "./family";
import {
  boundKey,
  type Bound,
  type Relation,
  type RelationBoard,
  type Span,
} from "./relations";

const TYPES = ["character", "item", "organization", "place", "term"];

export function typeName(code: string): string {
  return t(`relations.type.${TYPES.includes(code) ? code : "other"}`);
}

export interface MomentOption {
  readonly value: string;
  readonly label: string;
}

// Chương theo thứ tự ghi, cảnh đứng ngay sau Chương của nó.
export function momentOptions(board: RelationBoard): MomentOption[] {
  return board.chapters.flatMap(({ chapter_id, title, chapter_no, scenes }) => [
    {
      value: chapter_id,
      label:
        chapter_no === null
          ? title
          : t("relations.moment.chapter", { no: chapter_no, title }),
    },
    ...scenes.map((scene) => ({
      value: scene.scene_id,
      label: t("relations.moment.scene", { title: scene.title }),
    })),
  ]);
}

export function boundName(board: RelationBoard, bound: Bound): string {
  if (bound.mode === "unknown" || bound.mode === "ongoing")
    return t(`relations.bound.${bound.mode}`);
  return (
    momentOptions(board).find(({ value }) => value === boundKey(bound))
      ?.label ?? t("relations.bound.gone")
  );
}

export function spansText(
  board: RelationBoard,
  spans: readonly Span[],
): string {
  if (spans.length === 0) return t("relations.span.always");
  return spans
    .map(({ start, end }) =>
      t("relations.span.range", {
        start: boundName(board, start),
        end: boundName(board, end),
      }),
    )
    .join(" · ");
}

function profileName(board: RelationBoard, id: string): string {
  return board.profiles.get(id)?.title ?? t("relations.type.other");
}

// Câu theo chiều đã lưu, ví dụ «Ông Sáu đang giữ Đèn bão».
export function sentence(
  board: RelationBoard,
  relation: Pick<Relation, "type_id" | "source_id" | "target_id">,
): string {
  return t("relations.sentence", {
    source: profileName(board, relation.source_id),
    type: board.types.get(relation.type_id)?.name ?? "",
    target: profileName(board, relation.target_id),
  });
}

// Câu nhìn từ đầu kia; `null` khi loại không có tên ngược.
export function inverseSentence(
  board: RelationBoard,
  relation: Relation,
): string | null {
  const inverse = board.types.get(relation.type_id)?.inverse_name;
  return inverse
    ? t("relations.sentence", {
        source: profileName(board, relation.target_id),
        type: inverse,
        target: profileName(board, relation.source_id),
      })
    : null;
}

function eitherOf(words: readonly string[]): string {
  const last = words.at(-1) ?? "";
  return words.length < 2
    ? last
    : t("relations.kin.or", { first: words.slice(0, -1).join(", "), last });
}

// «bác hoặc chú», hoặc đường đi «cha của ông nội» khi bảng xưng hô không có từ.
export function kinText(kin: Kin | null): string {
  const word = (code: string) => t(`relations.term.${code}`);
  if (!kin) return t("relations.kin.not_computed");
  if (kin.terms.length > 0) return eitherOf(kin.terms.map(word));
  return kin.path
    .map(word)
    .reduceRight((base, who) => t("relations.kin.of", { who, base }));
}

// Kiểu của cạnh gia đình, tình trạng ở mốc, rồi khoảng.
export function familyEdgeText(
  board: RelationBoard,
  { relation, type, kind, former, uncertain }: FamilyEdge,
): string {
  const name =
    kind === "parent"
      ? (relation.variant ?? type.variants?.[0] ?? type.name)
      : type.name;
  const state = former
    ? t("relations.family_tree.former", { relation: name })
    : uncertain
      ? t("relations.map.uncertain", { relation: name })
      : name;
  return relation.spans.length === 0
    ? state
    : t("relations.family_tree.with_span", {
        relation: state,
        span: spansText(board, relation.spans),
      });
}
