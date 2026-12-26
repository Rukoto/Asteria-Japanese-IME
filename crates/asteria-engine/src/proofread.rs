//! 書き終えた文の、変換の間違い(「機能は雨だった」の「機能」)を探す(docs/adr/0111)。
//!
//! 語ごとに、同じ読みの別の語(昨日・帰納 …)へ替えた文を作り、文全体の自然さを LLM で比べる。書いた人が選んだ字なので、
//! 変換のときより慎重に、はっきり差があるときだけ指摘する。正しい字への余計な指摘は、見落としより困る。
//!
//! - もっとよく使う語に替えるときは、よく使う分を引く([`crate::repeat`] と同じ)。
//! - 送りがなだけの違い(組み換え・組替え)は、間違いではないので指摘しない。
//!
//! 読みは、書いた人の頭の中にしかないので、変換器の逆引きで求めたものを受け取る。読みと字が対応しない文は見ない。

use std::ops::Range;

use asteria_dict::Dictionary;
use asteria_lm::rerank::{CancelToken, Scorer};

use crate::rank::notation_only;
use crate::repeat::{alternatives, Sentence};
use crate::{hira_to_kata, knobs};

/// 1 回に採点する文の数。
const BATCH: usize = 24;
/// 1 つの文で比べる字数の合計の上限。超える分の案は、よく使う語から順に残す。
const MAX_CHARS: usize = 4000;

/// もっとよく使う語へ替えるときに引く分の重み。
fn common_weight() -> f64 {
    knobs::number("ASTERIA_ENGINE_PROOFREAD_COMMON", 1.0)
}

/// これ以上なら指摘する(自然対数)。
fn accept() -> f64 {
    knobs::number("ASTERIA_ENGINE_PROOFREAD_ACCEPT", 8.0)
}

/// 語を別の表記に替えてみた結果 1 つ。
#[derive(Debug, Clone, PartialEq)]
pub struct Trial {
    /// 文の中の場所(文字数で数える)。
    pub at: Range<usize>,
    /// 書いてある表記。
    pub written: String,
    /// 替えた表記。
    pub right: String,
    /// 文全体の自然さが、どれだけ上がるか(自然対数)。
    pub gain: f64,
    /// 書いてある表記より、どれだけよく使うか(自然対数)。
    pub common: f64,
}

impl Trial {
    /// どれだけはっきりした間違いか。
    pub fn score(&self) -> f64 {
        self.gain - common_weight() * self.common
    }
}

/// 文 `surface`(読み `reading`)の語を、1 つずつ別の表記に替えて比べる。打ち切られたら `None`。
pub fn trials(
    dict: &Dictionary,
    scorer: &mut dyn Scorer,
    reading: &str,
    surface: &str,
    left_context: &str,
    cancel: &CancelToken,
) -> Option<Vec<Trial>> {
    let Some(sentence) = Sentence::new(dict, &hira_to_kata(reading), surface) else {
        return Some(Vec::new());
    };
    let mut found: Vec<(Trial, String)> = Vec::new();
    let mut begin = 0;
    for (i, word) in sentence.0.iter().enumerate() {
        let at = begin..begin + word.text.chars().count();
        begin = at.end;
        if word.group.is_none() {
            continue;
        }
        for alt in alternatives(dict, word) {
            if notation_only(&word.text, &alt.text) {
                continue;
            }
            let whole = sentence.whole(Some((i, &alt.text)));
            let trial = Trial {
                at: at.clone(),
                written: word.text.clone(),
                right: alt.text,
                gain: 0.0,
                common: alt.common,
            };
            found.push((trial, whole));
        }
    }
    found.truncate(MAX_CHARS / begin.max(1));
    if found.is_empty() {
        return Some(Vec::new());
    }
    let texts: Vec<String> = std::iter::once(surface.to_owned())
        .chain(found.iter().map(|(_, whole)| whole.clone()))
        .collect();
    let mut scores = Vec::with_capacity(texts.len());
    for part in texts.chunks(BATCH) {
        let some = scorer.lm_scores(left_context, part, cancel)?;
        if some.len() != part.len() {
            return None;
        }
        scores.extend(some);
    }
    Some(
        found
            .into_iter()
            .zip(&scores[1..])
            .map(|((mut trial, _), score)| {
                trial.gain = f64::from(*score) - f64::from(scores[0]);
                trial
            })
            .collect(),
    )
}

/// 文 `surface`(読み `reading`)の変換の間違いを、前から順に返す。打ち切られたら `None`。
pub fn mistakes(
    dict: &Dictionary,
    scorer: &mut dyn Scorer,
    reading: &str,
    surface: &str,
    left_context: &str,
    cancel: &CancelToken,
) -> Option<Vec<Trial>> {
    let accept = accept();
    let mut found: Vec<Trial> = Vec::new();
    for trial in trials(dict, scorer, reading, surface, left_context, cancel)? {
        if !trial.score().is_finite() || trial.score() < accept {
            continue;
        }
        // 1 つの語には、いちばんはっきりした表記を 1 つだけ。
        match found.last_mut().filter(|best| best.at == trial.at) {
            Some(best) if best.score() >= trial.score() => {}
            Some(best) => *best = trial,
            None => found.push(trial),
        }
    }
    Some(found)
}
