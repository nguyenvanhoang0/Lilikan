use std::convert::Infallible;

use serde_json::json;

use super::*;

type Body = Vec<(String, Vec<char>)>;

fn flat(body: &Body) -> Flat {
    let nodes: Vec<_> = body
        .iter()
        .map(|(id, text)| {
            json!({
                "type": "paragraph", "attrs": {"id": id},
                "content": [{"type": "text", "text": text.iter().collect::<String>()}]
            })
        })
        .collect();
    Flat::new(&Text::new(&json!({"type": "doc", "content": nodes})))
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) as usize % limit
    }

    fn text(&mut self, longest: usize) -> Vec<char> {
        const PIECES: [&str; 10] = [
            "Sáu", " cười", " ", ".", "Gió", " bến", "\u{301}", "a", "sáu", " Bến",
        ];
        (0..self.below(longest + 1))
            .flat_map(|_| PIECES[self.below(PIECES.len())].chars())
            .collect()
    }

    /// Một lượt sửa như trong trình soạn thảo: gõ, xóa, tách, nối, bỏ, thêm hay kéo một đoạn.
    fn edit(&mut self, body: &mut Body, fresh: &mut usize) {
        let at = self.below(body.len());
        let cut = self.below(body[at].1.len() + 1);
        *fresh += 1;
        let id = format!("n{fresh}");
        match self.below(8) {
            0..=2 => {
                let to = (cut + self.below(8)).min(body[at].1.len());
                let added = self.text(3);
                body[at].1.splice(cut..to, added);
            }
            3 => {
                let below = body[at].1.split_off(cut);
                body.insert(at + 1, (id, below));
            }
            4 if at + 1 < body.len() => {
                let (_, below) = body.remove(at + 1);
                let from = self.below(below.len() + 1);
                body[at].1.truncate(cut.max(1));
                body[at].1.extend(&below[from..]);
            }
            5 if body.len() > 1 => drop(body.remove(at)),
            6 => {
                let text = self.text(5);
                body.insert(at + 1, (id, text));
            }
            _ => {}
        }
    }
}

// Nghiệm thu P-G36, Bất biến 4: sửa, tách, nối ngẫu nhiên không làm hai vùng rời nhau chồng nhau hay
// đổi thứ tự, và vùng không ra ngoài bản văn. Vùng giáp nhau, cách nhau hay qua nhiều đoạn đều vậy.
#[test]
fn separate_spans_stay_separate_and_in_order() {
    let mut dice = Dice(11);
    let mut survived = 0;
    for round in 0..20_000 {
        let before: Body = (0..1 + dice.below(4))
            .map(|index| (format!("p{index}"), dice.text(8)))
            .collect();
        let mut after = before.clone();
        let mut fresh = 0;
        for _ in 0..1 + dice.below(3) {
            dice.edit(&mut after, &mut fresh);
        }
        let (old, new) = (flat(&before), flat(&after));
        let mut cuts: Vec<_> = (0..6).map(|_| dice.below(old.chars.len() + 1)).collect();
        if dice.below(2) == 0 {
            // Hai vùng giáp nhau.
            cuts[2] = cuts[1];
        }
        cuts.sort_unstable();
        let spans: Vec<_> = cuts
            .chunks(2)
            .map(|cut| cut[0]..cut[1])
            .filter(|span| !span.is_empty())
            .collect();
        let mut alignment = Alignment::new(&old, &new, Marks::new(spans.iter().cloned()));
        let places: Vec<_> = spans
            .iter()
            .filter_map(|span| {
                let Ok(place) = alignment.follow(span, &mut || Ok::<_, Infallible>(()));
                place.map(|(place, _)| place)
            })
            .collect();
        survived += places.len();
        assert!(places.iter().all(|place| place.end <= new.chars.len()));
        assert!(
            places.windows(2).all(|pair| pair[0].end <= pair[1].start),
            "round {round}: {before:?} → {after:?}: {spans:?} → {places:?}"
        );
    }
    assert!(survived > 20_000, "{survived}");
}
