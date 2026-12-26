// Hồ sơ Wiki và tên chưa xác nhận ở mục Từ khóa Wiki (phiếu P-B98).
import type { CheckReport } from "./checks";
import type { NamedText, NameMatch } from "./names";

export interface WikiEntry {
  readonly id: string;
  readonly name: string;
  readonly aliases: readonly string[];
  readonly kind: string;
}

// Chữ trong bài có thể là bí danh của một hồ sơ.
export interface WikiCandidate {
  readonly id: string;
  readonly text: string;
  readonly entryId: string;
}

export interface WikiNames {
  readonly entries: readonly WikiEntry[];
  readonly candidates: readonly WikiCandidate[];
}

export interface MentionRow {
  readonly entry: WikiEntry;
  readonly match: NameMatch;
}

export interface CandidateRow extends MentionRow {
  readonly candidate: WikiCandidate;
}

// Khóa của dòng, cũng là `id` của tên trong kết quả tính.
export const entryKey = (id: string): string => `entry:${id}`;
export const candidateKey = (id: string): string => `candidate:${id}`;

export const namedTexts = ({ entries, candidates }: WikiNames): NamedText[] => [
  ...entries.map(({ id, name, aliases }) => ({
    id: entryKey(id),
    texts: [name, ...aliases],
    confirmed: true,
  })),
  ...candidates.map(({ id, text }) => ({
    id: candidateKey(id),
    texts: [text],
    confirmed: false,
  })),
];

// Hồ sơ nhắc nhiều đứng trước.
export function mentionRows(
  { names }: CheckReport,
  { entries }: WikiNames,
): MentionRow[] {
  return entries
    .flatMap((entry) => {
      const match = names.find(({ id }) => id === entryKey(entry.id));
      return match ? [{ entry, match }] : [];
    })
    .sort((a, b) => b.match.ranges.length - a.match.ranges.length);
}

export function candidateRows(
  { names }: CheckReport,
  { entries, candidates }: WikiNames,
): CandidateRow[] {
  return candidates.flatMap((candidate) => {
    const match = names.find(({ id }) => id === candidateKey(candidate.id));
    const entry = entries.find(({ id }) => id === candidate.entryId);
    return match && entry ? [{ candidate, entry, match }] : [];
  });
}
