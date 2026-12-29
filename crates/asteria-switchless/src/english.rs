//! 英単語の表。綴りの順に並べ、語そのものと「その綴りで始まる語の全部」の出やすさを引く。

/// 出た回数をコスト(500 で自然対数の 1。Mozc の辞書と同じ)に直すときの、文章全体の語の数。
const TOTAL: f64 = 1e9;
const COST_PER_NAT: f64 = 500.0;
/// 回数の分からない語(カタカナ英語辞書だけにある語)の、仮の回数。
const UNCOUNTED: u64 = 110;
const LETTERS: std::ops::RangeInclusive<usize> = 1..=24;

/// 英単語(小文字の綴り)と、日本語の文章に出た回数。
#[derive(Debug, Default)]
pub struct EnglishTable {
    text: Box<str>,
    /// 綴りの順に、`text` の中の終わりの位置と、そこまでの回数の合計。
    ends: Vec<(u32, u64)>,
}

fn cost(count: u64) -> i32 {
    (COST_PER_NAT * (TOTAL / count.max(1) as f64).ln()) as i32
}

impl EnglishTable {
    /// `english.dat` の `#words` の行(綴り・回数・表記)と、カタカナ英語辞書(カタカナ・英語)から作る。
    pub fn parse(counts: &str, katakana: &str) -> Self {
        let body = counts.split_once("#words\n").map_or("", |(_, body)| body);
        let counted = body
            .lines()
            .take_while(|line| !line.starts_with('#'))
            .filter_map(|line| {
                let mut fields = line.split('\t');
                Some((fields.next()?.to_owned(), fields.next()?.parse().ok()?))
            });
        let others = katakana
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split('\t').nth(1))
            .map(|word| (word.trim().to_ascii_lowercase(), UNCOUNTED));
        Self::from_words(counted.chain(others))
    }

    pub fn from_words(words: impl IntoIterator<Item = (String, u64)>) -> Self {
        let mut words: Vec<(String, u64)> = words
            .into_iter()
            .filter(|(word, _)| {
                LETTERS.contains(&word.len()) && word.bytes().all(|b| b.is_ascii_lowercase())
            })
            .collect();
        // 同じ綴りは、回数の多い方を残す。
        words.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
        words.dedup_by(|later, first| later.0 == first.0);
        let (mut text, mut ends, mut sum) = (String::new(), Vec::with_capacity(words.len()), 0);
        for (word, count) in words {
            text.push_str(&word);
            sum += count;
            ends.push((text.len() as u32, sum));
        }
        Self {
            text: text.into(),
            ends,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }

    fn word(&self, at: usize) -> &str {
        let start = at.checked_sub(1).map_or(0, |before| self.ends[before].0);
        &self.text[start as usize..self.ends[at].0 as usize]
    }

    fn sum_before(&self, at: usize) -> u64 {
        at.checked_sub(1).map_or(0, |before| self.ends[before].1)
    }

    /// 条件に合わない最初の位置。条件は、綴りの順に「合う」が続いた後は「合わない」だけになること。
    fn partition(&self, mut holds: impl FnMut(&str) -> bool) -> usize {
        let (mut low, mut high) = (0, self.ends.len());
        while low < high {
            let middle = (low + high) / 2;
            if holds(self.word(middle)) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }

    /// 綴り(小文字)のコスト。表になければ `None`。
    pub fn cost(&self, word: &str) -> Option<i32> {
        let at = self.partition(|w| w < word);
        (at < self.ends.len() && self.word(at) == word)
            .then(|| cost(self.ends[at].1 - self.sum_before(at)))
    }

    /// `prefix` で始まる語のどれかを打っているときのコスト。そういう語がなければ `None`。
    pub fn cost_of_prefix(&self, prefix: &str) -> Option<i32> {
        let from = self.partition(|w| w < prefix);
        let to = self.partition(|w| w < prefix || w.starts_with(prefix));
        (from < to).then(|| cost(self.sum_before(to) - self.sum_before(from)))
    }
}
