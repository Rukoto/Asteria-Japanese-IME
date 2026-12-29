# 使い方のふりかえりと、応援のお願いの窓(2026-12-29)

[ADR 0113](../adr/0113-recap-window.md)。応援のお願いを、Windows の通知から、画面の右下に自分で描く窓に変えた。

## 部品の試験

`//gui/tool:kotori_support_reminder_test`(16 個)。いつ・何を頼むか(3 日後の Star、14 日と 1,000 回の後の応援)、答えごとの休み(2 週間・30 日・90 日・次の日)、前の版から
使っている人と前の版で止めた人、答えを保存できないときは出さないこと、開くページを決めた所に限ること、数字の書き方、どのボタンも答えを返すこと、フォーカスを取らないこと。

## 本物の Windows で

GitHub の使い捨ての Windows(windows-2025)に MSI を入れ、`mozc/tools/app_matrix.py --apps support` で、出し方からボタンまでを通した。

| 見たこと | 1 回目 | 直した後 |
| --- | --- | --- |
| 入力欄が前面のまま窓が出て、窓が出ている間も「かな」と打てる | ○ | ○ |
| 全画面のアプリ(Edge の全画面表示)が前にある間は隠れ、終わると戻る | × | ○ |
| 「今後は表示しない」で消え、止めたことが残る | ○ | ○ |
| 「応援する」で消え、次に頼む日が先に延び、ページが開く | ○ | ○ |

- 1 回目: MSI は [run 52519194910](https://github.com/aruiki/Asteria-Japanese-IME/actions/runs/52519194910)、試験は [run 52543856005](https://github.com/aruiki/Asteria-Japanese-IME/actions/runs/52543856005)。
  全画面かどうかを Windows に聞くと「静かにする時間」(6)と返り、全画面だと分からなかった。使い始めの 1 時間は、いつもこう答える。前にある窓が画面の全体を覆って
  いるかを、自分でも見るようにした(`FrontCoversScreen`)。
- 直した後: MSI は [run 52545151710](https://github.com/aruiki/Asteria-Japanese-IME/actions/runs/52545151710)、試験は
  [run 52552666022](https://github.com/aruiki/Asteria-Japanese-IME/actions/runs/52552666022)。このときも Windows の答えは 6 で、自分で見る方法だけで隠れた。

どちらの MSI も、「応援する」の後は 180 日、× の後は 30 日休む作りだった。その後、90 日と 2 週間に変えた(利用者の指示、12/30)。変えた後の日数は部品の試験で確かめ、
本物の Windows での結果は、その版を公開するときの記録([release-v5182](release-v5182-20261230.md))に書く。

応援のページ(`https://stemstudio.dev/asteria/support?from=app`)が開き、ページの中の 3 つのボタンの先(OFUSE、note の記事、note のメンバーシップ)も開くことを見た(12/30)。
支払いは試していない。

## 確かめていないこと

- ゲーム(DirectX の全画面)での動き。Edge の全画面表示だけで確かめた。
- 画面が 2 つ以上ある PC で、別の画面のアプリが全画面のとき。
- 15 秒止まるのを待つ間に、打ち続ける人にいつ出るか。使い捨ての Windows では、入力が止まった状態で出した。
