# The words of the interface in Easy Japanese (やさしい日本語).
#
# Every catalog has exactly the same messages. Only numbers are filled in:
# text from outside, such as the name of a place, never passes through a
# message.
#
# How this catalog is written:
#
# * short sentences, one thing in each, in the です/ます form;
# * plain words; a loanword or a technical word is explained where it appears;
# * a reading for every kanji, written as 場所《ばしょ》: the reading in 《》
#   belongs to the kanji just before it. Where the annotated text is not a
#   run of kanji alone, a ｜ marks its start: ｜1日《ついたち》. A test fails
#   when a kanji has no reading.

## The site

site-name = satorom
site-tagline = みんなで つくる、まちの バリアフリー情報《じょうほう》
skip-to-content = 本文《ほんぶん》へ いく
nav-main-label = サイトの 案内《あんない》
nav-home = ホーム
nav-places = 場所《ばしょ》を さがす
nav-about = この サイトに ついて
nav-sources = データを 出《だ》した ところ
nav-accessibility = 使《つか》いやすさ
nav-language-label = ことば
external-link = （外《そと》の サイト）
demo-banner-title = これは デモ（見本《みほん》）です
demo-banner-text = この サイトの 市《し》や 町《まち》、場所《ばしょ》、データは ぜんぶ つくった ものです。本当《ほんとう》の 場所《ばしょ》の 情報《じょうほう》では ありません。
footer-software = satorom は、だれでも プログラムを 見《み》る ことが できる ソフトウェアです（Apache License 2.0）。
footer-source-code = プログラム（ソースコード）

## Dates and values

date-full = { $year }年《ねん》{ $month }月《がつ》{ $day ->
    [1] ｜1日《ついたち》
    [2] ｜2日《ふつか》
    [3] ｜3日《みっか》
    [4] ｜4日《よっか》
    [5] ｜5日《いつか》
    [6] ｜6日《むいか》
    [7] ｜7日《なのか》
    [8] ｜8日《ようか》
    [9] ｜9日《ここのか》
    [10] ｜10日《とおか》
    [14] ｜14日《じゅうよっか》
    [20] ｜20日《はつか》
    [24] ｜24日《にじゅうよっか》
   *[other] { $day }日《にち》
}
value-yes = あります
value-no = ありません
value-count = { $count }
unit-mm = { $value } ミリメートル
unit-permille = { $value } パーミル

## Kinds of place and attributes

kind-toilet = みんなが 使《つか》える トイレ（公衆《こうしゅう》トイレ）
attribute-toilet-wheelchair_accessible = 車《くるま》いすで 使《つか》える トイレ
attribute-toilet-ostomate_facility = オストメイトの 人《ひと》の ための 設備《せつび》
attribute-toilet-baby_care_facility = 赤《あか》ちゃんの ための 設備《せつび》（おむつを かえる 台《だい》など）
attribute-toilet-accessible_stall_count = バリアフリートイレの 数《かず》
attribute-toilet-all_gender_stall_count = 男《おとこ》の人《ひと》も 女《おんな》の人《ひと》も 使《つか》える トイレの 数《かず》

## How a statement was established

method-official_dataset = 役所《やくしょ》が 出《だ》した データ
method-owner_statement = 建物《たてもの》を 管理《かんり》する 人《ひと》の 説明《せつめい》
method-on_site = その 場所《ばしょ》で 見《み》て たしかめた
method-steward_check = その 場所《ばしょ》で、決《き》まった やりかたで たしかめた

## The state of a piece of information

status-current = 新《あたら》しい 情報《じょうほう》です
status-stale = 古《ふる》い 情報《じょうほう》かも しれません
status-disputed = ちがう 情報《じょうほう》が あります

## Home

home-title = まちの バリアフリー情報《じょうほう》を さがす
home-lead = 車《くるま》いすで 使《つか》える トイレなど、出《で》かける 前《まえ》に 知《し》りたい 情報《じょうほう》を 見《み》る ことが できます。いつの 情報《じょうほう》か、どうやって 知《し》った 情報《じょうほう》かも わかります。
home-areas-title = 地域《ちいき》から さがす
home-area-count = { $count }件《けん》
home-all-places = ぜんぶの 場所《ばしょ》を 見《み》る
home-no-data = まだ 場所《ばしょ》の 情報《じょうほう》が ありません。
home-what-title = この サイトで わかる こと
home-what-places = 役所《やくしょ》が 出《だ》した データから つくった、場所《ばしょ》ごとの バリアフリー情報《じょうほう》。
home-what-dates = それぞれの 情報《じょうほう》の 日《ひ》にちと、情報《じょうほう》を 知《し》った 方法《ほうほう》。
home-what-unknown = まだ 情報《じょうほう》が ない こと。「情報《じょうほう》が ない」は「設備《せつび》が ない」と いう 意味《いみ》では ありません。
home-trust-title = 情報《じょうほう》の 読《よ》みかた
home-trust-text = この サイトは、場所《ばしょ》に 点数《てんすう》を つけません。だれが、いつ、どうやって 知《し》った 情報《じょうほう》かを、そのまま 見《み》せます。
home-trust-link = 情報《じょうほう》の 読《よ》みかたを もっと 見《み》る

## The list of places

places-title = 場所《ばしょ》を さがす
filter-title = 場所《ばしょ》を えらぶ
filter-area-label = 地域《ちいき》
filter-area-all = ぜんぶの 地域《ちいき》
filter-features-legend = 設備《せつび》
filter-features-hint = えらんだ 設備《せつび》が ぜんぶ「あります」と なって いる 場所《ばしょ》だけを 見《み》せます。
filter-submit = この 条件《じょうけん》で 見《み》る
filter-reset = 条件《じょうけん》を なくす
results-title = 結果《けっか》
results-summary = ぜんぶで { $total }件《けん》 あります。{ $from }から { $to }までを 見《み》せて います。
results-none = 条件《じょうけん》に 合《あ》う 場所《ばしょ》は ありません。
results-none-hint = 条件《じょうけん》を 少《すく》なく するか、ほかの 地域《ちいき》を えらんで ください。
results-beyond = この ページには 場所《ばしょ》が ありません。
results-first-page = 最初《さいしょ》の ページへ
pagination-label = ページを かえる
pagination-previous = 前《まえ》の ページ
pagination-next = 次《つぎ》の ページ
pagination-position = ぜんぶで { $pages }ページ あります。いまは { $page }ページ目《め》です。
summary-none = バリアフリー情報《じょうほう》は まだ ありません

## One place

place-reading-label = よみかた
place-name-ja-label = 日本語《にほんご》の 名前《なまえ》
place-kind-label = 種類《しゅるい》
place-area-label = 地域《ちいき》
place-address-label = 住所《じゅうしょ》
place-whereabouts-label = 場所《ばしょ》の 説明《せつめい》
place-position-label = 位置《いち》
place-latitude-label = 緯度《いど》
place-longitude-label = 経度《けいど》
place-map-link = 地図《ちず》を ひらく（地理院地図《ちりいんちず》）
conditions-title = バリアフリー情報《じょうほう》
conditions-intro = それぞれの 情報《じょうほう》に、日《ひ》にちと、情報《じょうほう》を 知《し》った 方法《ほうほう》を 書《か》いて います。
condition-status-label = 情報《じょうほう》の 状態《じょうたい》
condition-date-label = 情報《じょうほう》の 日《ひ》にち
condition-methods-label = 情報《じょうほう》を 知《し》った 方法《ほうほう》
condition-sources-label = 同《おな》じ ことを 言《い》って いる 人《ひと》や ところの 数《かず》
status-stale-note = 「古《ふる》い 情報《じょうほう》かも しれません」と 書《か》いて ある 情報《じょうほう》は、情報《じょうほう》の 日《ひ》にちから、長《なが》い 時間《じかん》が たって います。出《で》かける 前《まえ》に、その 場所《ばしょ》に 聞《き》いて ください。
status-disputed-note = 「ちがう 情報《じょうほう》が あります」と 書《か》いて ある ところには、ほかの 人《ひと》からの ちがう 情報《じょうほう》が あります。だれかが たしかめるまで、どちらが 正《ただ》しいか わかりません。
differences-title = ほかの 情報《じょうほう》
difference-current = いまの 情報《じょうほう》と ちがう 情報《じょうほう》
difference-earlier = 前《まえ》の 情報《じょうほう》
unknown-title = まだ 情報《じょうほう》が ない こと
unknown-intro = 次《つぎ》の ことは、まだ 情報《じょうほう》が ありません。「設備《せつび》が ない」と いう 意味《いみ》では ありません。
place-sources-title = 情報《じょうほう》を 出《だ》した ところ
place-back = 場所《ばしょ》を さがす ページに もどる

## Sources

sources-title = データを 出《だ》した ところ
sources-intro = この サイトは、次《つぎ》の 役所《やくしょ》などが 出《だ》した データを 使《つか》って います。見《み》やすい 形《かたち》に かえて 見《み》せて います。
sources-none = まだ データが ありません。
source-publisher-label = データを 出《だ》した ところ
source-license-label = ライセンス（使《つか》う ときの きまり）
source-as-of-label = データの 日《ひ》にち
source-places-label = この データから つくった 場所《ばしょ》の 数《かず》
source-credit-label = 出典《しゅってん》（この データを 使《つか》う ときに 書《か》く ことば）
source-page-link = データが ある ページ

## About

about-title = この サイトに ついて
about-what-title = satorom とは
about-what-text = satorom は、まちの バリアフリー情報《じょうほう》を、みんなで いっしょに つくる ための しくみです。住《す》んで いる 人《ひと》、障害《しょうがい》の ある 人《ひと》、地域《ちいき》の グループ、お店《みせ》や 会社《かいしゃ》、役所《やくしょ》が いっしょに つくります。
about-stage-text = いまは 最初《さいしょ》の 段階《だんかい》です。役所《やくしょ》が 出《だ》した データを、出《だ》した ところと 日《ひ》にちと いっしょに 見《み》せて います。使《つか》う 人《ひと》が 情報《じょうほう》を 送《おく》る しくみと、よく する ための 意見《いけん》を とどける しくみは、これから、障害《しょうがい》の ある 人《ひと》など、まちで こまる ことが ある 人《ひと》たちと いっしょに つくります。
about-reading-title = 情報《じょうほう》の 読《よ》みかた
about-reading-event = 場所《ばしょ》の ようすは 変《か》わります。この サイトは「だれが、いつ、どうやって 知《し》ったか」と いっしょに 情報《じょうほう》を あつめて 見《み》せます。役所《やくしょ》が 出《だ》した データの 日《ひ》にちは、その データの 日《ひ》にちです。その 日《ひ》に だれかが その 場所《ばしょ》で 見《み》て たしかめた、と いう 意味《いみ》では ありません。
about-reading-date = 情報《じょうほう》の 日《ひ》にちが 古《ふる》い ときは「古《ふる》い 情報《じょうほう》かも しれません」と 書《か》きます。
about-reading-dispute = ちがう 情報《じょうほう》が ある ときは、かくさないで「ちがう 情報《じょうほう》が あります」と 書《か》きます。
about-reading-unknown = 情報《じょうほう》が ない ときは「まだ 情報《じょうほう》が ない」と 書《か》きます。「設備《せつび》が ない」と いう 意味《いみ》では ありません。
about-reading-score = 場所《ばしょ》に 点数《てんすう》や 順番《じゅんばん》は つけません。必要《ひつよう》な 設備《せつび》は、人《ひと》に よって ちがうからです。
about-limits-title = この サイトで できない こと
about-limits-guarantee = この サイトの 情報《じょうほう》は、いまの 場所《ばしょ》の ようすと ちがう ことが あります。大切《たいせつ》な 用事《ようじ》の 前《まえ》には、その 場所《ばしょ》に 聞《き》いて ください。
about-limits-emergency = 道《みち》に 穴《あな》が ある とき、道《みち》に ものが 落《お》ちて いる ときなど、急《いそ》ぐ ときは、この サイトを 使《つか》わないで ください。電話《でんわ》の「#9910」か、市《し》や 町《まち》の 役所《やくしょ》に 知《し》らせて ください。
about-privacy-title = プライバシー（あなたの 情報《じょうほう》を 守《まも》る こと）
about-privacy-text = この サイトは、Cookie（クッキー）を 使《つか》いません。あなたを 追跡《ついせき》しません（あなたが 見《み》た ページを あつめて、あなたの ことを 調《しら》べる ことは しません）。いまは、名前《なまえ》を 登録《とうろく》する ことや、情報《じょうほう》を 送《おく》る ことは できません。
about-open-title = オープンソース
about-open-text = satorom の プログラムは、だれでも 見《み》る ことが できます。よく する ために、だれでも 参加《さんか》できます。

## Accessibility

accessibility-title = 使《つか》いやすさ（アクセシビリティ）
accessibility-goal-title = 目標《もくひょう》
accessibility-goal-text = この サイトは、「JIS X 8341-3:2016」と いう きまりの レベル AA を 守《まも》る ことを 目標《もくひょう》に して います。「WCAG 2.2」と いう きまりの レベル A と AA も 目標《もくひょう》に して います。
accessibility-state-title = いまの 状態《じょうたい》
accessibility-state-text = この サイトは、いま つくって いる ところです。きまりを 守《まも》って いるか どうかの 試験《しけん》は、まだ して いません。みんなが 使《つか》う 前《まえ》に、障害《しょうがい》の ある 人《ひと》と 専門家《せんもんか》が たしかめる 予定《よてい》です。
accessibility-done-title = 気《き》を つけて いる こと
accessibility-done-script = JavaScript が なくても、ぜんぶの ページを 使《つか》える ように つくって います。
accessibility-done-keyboard = キーボードだけで 使《つか》える ように つくって います。
accessibility-done-structure = 見出《みだ》しや、入力《にゅうりょく》する ところの 名前《なまえ》が、読《よ》み上《あ》げの ソフトに 伝《つた》わる ように つくって います。
accessibility-done-zoom = 字《じ》を 大《おお》きく しても、小《ちい》さい 画面《がめん》でも、読《よ》みやすい ように つくって います。
accessibility-done-color = 色《いろ》だけで 情報《じょうほう》を 伝《つた》えません。かならず 字《じ》でも 書《か》きます。
accessibility-known-title = わかって いる 問題《もんだい》
accessibility-known-ruby = やさしい 日本語《にほんご》の ページの ふりがなは、読《よ》み上《あ》げの ソフトに よっては、2回《かい》 読《よ》まれる ことが あります。
accessibility-known-map = 地図《ちず》は 外《そと》の サイト（地理院地図《ちりいんちず》）で 見《み》ます。この サイトの 中《なか》に 地図《ちず》は ありません。位置《いち》は、住所《じゅうしょ》と 説明《せつめい》でも わかります。
accessibility-feedback-title = 意見《いけん》
accessibility-feedback-text = 使《つか》いにくい ところが あったら、教《おし》えて ください。プログラム（ソースコード）の ページで 受《う》けつけて います。

## Errors

error-not-found-title = ページが 見《み》つかりません
error-not-found-text = この アドレスの ページは ありません。ページの 場所《ばしょ》が 変《か》わったか、なくなったかも しれません。
error-bad-request-title = この アドレスは 正《ただ》しく ありません
error-bad-request-text = アドレスを 読《よ》む ことが できませんでした。場所《ばしょ》を さがす ページから、もう いちど やって ください。
error-unavailable-title = いまは 見《み》る ことが できません
error-unavailable-text = サーバー（コンピューター）で 問題《もんだい》が ありました。少《すこ》し 待《ま》ってから、もう いちど やって ください。
error-home-link = ホームへ
