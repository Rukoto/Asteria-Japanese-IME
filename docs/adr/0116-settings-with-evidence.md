# 0116. 設定画面を、根拠のある要素だけで作り直す

- 状態: 採用(利用者の指示、2026-12-30)。見た目の最後の判断は、取り込む前に利用者がする
- 関係: [ADR 0084](0084-web-settings.md)(WebView2 で開く。変えない)、[ADR 0099](0099-settings-five-pages.md)(5 ページ。「その他」の名前だけ「一般」に変える)、
  [確かめた記録](../verification/settings-redesign-20261230.md)

## 背景

利用者の指示は「UI を Apple 風に。配置、必要な要素、ボタンの形、ヘッダー・アプリの絵・アプリの名前が要るかどうかを、すべて根拠を持って決める」。
作っている途中で「虹色も入れる」「動きも入れる」が加わった。

Asteria は Windows のアプリなので、Apple の指針(Human Interface Guidelines、以下 HIG)だけでは決められない。Windows の指針と、スイッチの使いやすさを調べた
Nielsen Norman Group の記事も合わせて読んだ。Apple の画面・絵・文は写していない。

## 決めたことと根拠

| 要素 | 決めたこと | 根拠 |
| --- | --- | --- |
| ヘッダーの帯 | 置かない | Windows の題名の帯がすでにある。HIG [Toolbars] は、よく使う操作を置く場所としている。設定にはそういう操作がない |
| ページの題名 | 置く。短い 1 語。ホームにも付ける | HIG [Toolbars]: 題名は、いまどこにいるかを確かめるためにある。HIG [Settings]: いま見ている区分をいつも示す |
| アプリの名前 | 画面の中からなくす。Windows の題名の帯にだけ「Asteria」と出す(利用者の指示。前は「Asteria の設定」) | HIG [Toolbars]: アプリの名前は題名の役に立たない。Microsoft [Title bar]: アプリを見分けるのは窓の題名の帯の役目。スタート メニューの名前とも同じになる |
| アプリの絵 | 左上と、ホームの大きな月をなくす。「一般」のいちばん下に、名前・版と一緒に 1 つだけ置く | HIG [Branding]: 印は、要るとき以外は繰り返さない。Microsoft [App settings]: 絵・名前・版は、設定のいちばん下の「このアプリについて」に置く |
| 版の番号 | 左の一覧の下から「このアプリについて」へ移す | HIG [Sidebars]: 一覧の下の端に大事なものを置かない |
| 左の一覧と検索 | 残す。検索の「Ctrl+F」の札はなくす(キーは使える) | HIG [Settings]・[Sidebars]。設定は 46 個あり、探す手段が要る |
| ボタン | 高さ 28 px にそろえる。枠と影はなくす。塗るのは 1 画面に 1 つだけ。消すボタンは赤い字にして、塗らない。別の窓が開くボタンは「…」で終える | HIG [Buttons]: 大きさではなく見た目で差を付ける。目立つボタンは 1〜2 個まで。取り返しのつかない操作を、いちばん目立つボタンにしない。HIG [Accessibility]: 押す所は 28 × 28 pt |
| スイッチ | 横の「オン」「オフ」の字をなくす。つまみの位置と色で見せる | HIG [Toggles]: 行の中のスイッチに、状態の字は要らない。色だけに頼らない。NN/g [Toggle]: 1 語だけの字は、いまの状態か、押した後のことか迷う |
| 一覧から選ぶもの | いまの値を右にそろえ、上下の矢印を付ける | HIG [Pop-up buttons]: 選んだものを見せる。値が右の 1 列に並び、上から読める |
| 「候補に出すもの」 | 11 個の札をやめ、開くとチェックの一覧が出る 1 行にする。閉じている間は「すべて」「10 種類」と出す | HIG [Disclosure controls]: めったに変えないものは隠しておく。HIG [Toggles]: 関係のある項目の集まりはチェックで並べる |
| 字 | 行の名前は 14 px の普通の太さ。まとまりの名前を太くする。いちばん小さい字は 12 px | HIG [Typography]、Microsoft [Typography]: 本文は 14 px の普通の太さ、小さくても 12 px |
| 説明の文 | 名前だけで分かる所は消す。残す所は 1 文か 2 文 | HIG [Writing]、HIG [Settings] |
| 枠の中の枠 | なくす | HIG [Boxes]: 箱の中に箱を入れない |
| 「保存しました」 | 出さない。保存できなかったときだけ、理由と「もう一度保存」を出す | HIG [Feedback]: うまくいくのが当たり前のことは、知らせない |
| 開くページ | 前に見ていたページから開く | HIG [Settings]: 最後に見ていた区分に戻す |
| 窓の大きさ | 1,120 × 780 から 900 × 720 にする。中身の幅は 620 px まで | HIG [Settings]: 窓は中身に合わせる。Microsoft [App settings]: 1 列にして、広がりすぎないようにする |
| 「その他」の名前 | 「一般」にする | 配色や知らせなど、アプリ全体の設定が入っている。HIG [Settings] も、全体の設定をひとまとまりとして扱う |

応援の窓(ADR 0113)と候補の窓も、同じ根拠で見直した。どちらも変えない。

- 応援の窓は、頼まれずに出る。どのアプリが出したかを示す必要があるので、絵と名前を残す(HIG [Branding] の「要るとき」に当たる)。ボタンは同じ大きさで、塗るのは 1 つだけになっている。
- 候補の窓は、打っている文字のそばに出る。見出しも絵も名前もない今の形のままでよい。

## 虹色と動き

HIG [Branding] は、印の色を広く塗ると効き目が薄れるので、いちばん押してほしい操作や、選んでいる所の印に絞るよう勧めている。HIG [Motion] は、意味のない動きと、よく使う操作にいつも付く動きを
避けるよう勧めている。そこで、次の所だけに使う。

| 所 | 虹色 | 動き |
| --- | --- | --- |
| 左の一覧の、選んでいるページ | 一覧の上から下までを 1 本の虹とみなし、選んだページの高さの色を見せる | 次のページまで、色を変えながらすべる |
| 思考時間 | 帯が、つまみの位置まで虹色になる | 動かしている間だけ、つまみがその位置の色で光る |
| オンのスイッチ | 青から紫 | つまみと一緒に、左から色が広がる |
| 「応援する」 | 全部の色 | 指すと色が流れる |
| ホームの数 | 使わない | 窓を開いて最初の 1 回だけ、0 から数え上げる |

チェック、左の一覧の絵、注目の枠は、1 色(明るい配色で `#5856d6`)にする。白い字を置く虹色は、どこでも字との明るさの差が 4.7:1 以上になる色にした。
Windows で「アニメーション効果」を切っている人には、動きを出さない。ハイコントラストでは、虹色も使わず Windows の色だけにする。

## 選ばなかったこと

- **窓の題名を、見ているページの名前に変える。** HIG [Settings] はそう勧める。Windows では、窓の題名がタスク バーと Alt+Tab に出るので、「変換」とだけ出ると、どのアプリか分からない。
- **最小化と最大化のボタンを押せなくする。** 同じく HIG [Settings] の勧め。Windows の人は、設定の窓もタスク バーに残して使う。
- **選んでいるページを、右端が赤い 1 枚の虹で塗る。** 作って比べた。どのページでも左の一覧がいちばん目立ち、設定の中身が目に入りにくかった。
- **切り替えの印の色を緑にする。** HIG [Toggles] は既定の緑を勧めるが、アプリの色でもよいとしている。

## 影響

- 設定の項目(46 個)と、画面とアプリのやり取りは変えていない。保存した設定はそのまま読める。
- WebView2 がない PC で開く、前の形の設定画面は変えていない。

[Settings]: https://developer.apple.com/design/human-interface-guidelines/settings
[Toolbars]: https://developer.apple.com/design/human-interface-guidelines/toolbars
[Branding]: https://developer.apple.com/design/human-interface-guidelines/branding
[Sidebars]: https://developer.apple.com/design/human-interface-guidelines/sidebars
[Buttons]: https://developer.apple.com/design/human-interface-guidelines/buttons
[Accessibility]: https://developer.apple.com/design/human-interface-guidelines/accessibility
[Toggles]: https://developer.apple.com/design/human-interface-guidelines/toggles
[Pop-up buttons]: https://developer.apple.com/design/human-interface-guidelines/pop-up-buttons
[Disclosure controls]: https://developer.apple.com/design/human-interface-guidelines/disclosure-controls
[Typography]: https://developer.apple.com/design/human-interface-guidelines/typography
[Writing]: https://developer.apple.com/design/human-interface-guidelines/writing
[Boxes]: https://developer.apple.com/design/human-interface-guidelines/boxes
[Feedback]: https://developer.apple.com/design/human-interface-guidelines/feedback
[Motion]: https://developer.apple.com/design/human-interface-guidelines/motion
[App settings]: https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings
[Title bar]: https://learn.microsoft.com/windows/apps/design/basics/titlebar-design
[Toggle]: https://www.nngroup.com/articles/toggle-switch-guidelines/
