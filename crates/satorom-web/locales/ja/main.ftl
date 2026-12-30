# The words of the interface in Japanese.
#
# Every catalog has exactly the same messages. Only numbers are filled in:
# text from outside, such as the name of a place, never passes through a
# message.

## The site

site-name = satorom
site-tagline = みんなでつくる、まちのバリアフリー情報
skip-to-content = 本文へ移動
nav-main-label = サイト内の案内
nav-home = ホーム
nav-places = 場所の一覧
nav-about = このサイトについて
nav-sources = データの出典
nav-accessibility = アクセシビリティ
nav-language-label = 言語
external-link = （外部サイト）
demo-banner-title = これはデモです
demo-banner-text = 表示している自治体、場所、データはすべて架空のものです。実在の場所の情報ではありません。
footer-software = satorom はオープンソースのソフトウェアです（Apache License 2.0）。
footer-source-code = ソースコード

## Dates and values

date-full = { $year }年{ $month }月{ $day }日
value-yes = あり
value-no = なし
value-count = { $count }
unit-mm = { $value } ミリメートル
unit-permille = { $value } パーミル

## Kinds of place and attributes

kind-toilet = 公衆トイレ
attribute-toilet-wheelchair_accessible = 車椅子使用者用トイレ
attribute-toilet-ostomate_facility = オストメイト用設備
attribute-toilet-baby_care_facility = 乳幼児用設備（おむつ交換台など）
attribute-toilet-accessible_stall_count = バリアフリートイレの数
attribute-toilet-all_gender_stall_count = 男女共用トイレの数

## How a statement was established

method-official_dataset = 公的機関が公表したデータ
method-owner_statement = 施設の管理者による説明
method-on_site = 現地で確認
method-steward_check = 現地で点検（決められた手順による確認）

## The state of a piece of information

status-current = 新しい情報です
status-stale = 古い情報かもしれません
status-disputed = 報告がくいちがっています

## Home

home-title = まちのバリアフリー情報をさがす
home-lead = 車椅子で使えるトイレなど、出かける前に知りたい情報を、いつの情報か、どのように得られた情報かとあわせて表示します。
home-areas-title = 地域からさがす
home-area-count = { $count }件
home-all-places = すべての場所を見る
home-no-data = まだ表示できる場所がありません。
home-what-title = このサイトでわかること
home-what-places = 公的機関が公表しているデータにもとづく、場所ごとのバリアフリー情報。
home-what-dates = それぞれの情報の日付と、情報を得た方法。
home-what-unknown = まだ情報がない項目。「情報がない」は「設備がない」という意味ではありません。
home-trust-title = 情報の読みかた
home-trust-text = このサイトは、場所に点数をつけません。だれが、いつ、どのように得た情報なのかをそのまま表示します。
home-trust-link = 情報の読みかたをくわしく見る

## The list of places

places-title = 場所の一覧
filter-title = しぼりこむ
filter-area-label = 地域
filter-area-all = すべての地域
filter-features-legend = 設備
filter-features-hint = えらんだ設備がすべて「あり」と報告されている場所だけを表示します。
filter-submit = この条件で表示する
filter-reset = 条件をなくす
results-title = 結果
results-summary = { $total }件のうち { $from }件目から{ $to }件目
results-none = 条件に合う場所はありません。
results-none-hint = 条件をへらすか、ほかの地域をえらんでください。
results-beyond = このページには場所がありません。
results-first-page = 最初のページへ
pagination-label = ページの移動
pagination-previous = 前のページ
pagination-next = 次のページ
pagination-position = { $pages }ページのうち { $page }ページ目
summary-none = バリアフリー情報はまだありません

## One place

place-reading-label = よみ
place-name-ja-label = 日本語の名前
place-kind-label = 種類
place-area-label = 地域
place-address-label = 住所
place-whereabouts-label = 場所の説明
place-position-label = 位置
place-latitude-label = 緯度
place-longitude-label = 経度
place-map-link = 地理院地図でひらく
conditions-title = バリアフリー情報
conditions-intro = それぞれの情報に、日付と、情報を得た方法を表示しています。
condition-status-label = 状態
condition-date-label = 情報の日付
condition-methods-label = 情報を得た方法
condition-sources-label = 同じ内容を伝えている情報源の数
status-stale-note = 「古い情報かもしれません」と表示している情報は、情報の日付から時間がたっています。出かける前に、施設にたしかめることをおすすめします。
status-disputed-note = 「報告がくいちがっています」と表示している情報には、くいちがう報告があります。だれかが確認するまで、どちらが正しいかはわかりません。
differences-title = ほかの報告
difference-current = いまの情報とくいちがう報告
difference-earlier = 以前の報告
unknown-title = まだ情報がない項目
unknown-intro = 次の項目については、まだ情報がありません。「設備がない」という意味ではありません。
place-sources-title = 情報の出どころ
place-back = 場所の一覧にもどる

## Sources

sources-title = データの出典
sources-intro = このサイトは、次の機関が公表したデータを読みこみ、形式を変えて表示しています。内容は公表されたときのものです。
sources-none = まだ読みこんだデータはありません。
source-publisher-label = 公表した機関
source-license-label = ライセンス
source-as-of-label = データの日付
source-places-label = このデータにもとづく場所の数
source-credit-label = 出典の表示
source-page-link = 公表されているページ

## About

about-title = このサイトについて
about-what-title = satorom とは
about-what-text = satorom は、まちのバリアフリー情報を、住民、障害のある人、地域の団体、事業者、自治体がいっしょに育てていくための、オープンソースの基盤です。
about-stage-text = いまの版は最初の段階です。公的機関が公表しているオープンデータを、出どころと日付をつけて表示します。利用者による報告や、改善の提案をとどけるしくみは、これから当事者の方々といっしょにつくります。
about-reading-title = 情報の読みかた
about-reading-event = 場所の状態は変わります。このサイトは「だれが、いつ、どのように知ったか」とあわせて報告を記録し、それをまとめて表示します。公的機関が公表したデータの日付は、そのデータの日付です。その日にだれかが現地で確認したという意味ではありません。
about-reading-date = 情報の日付が古いときは「古い情報かもしれません」と表示します。
about-reading-dispute = 報告がくいちがうときは、どちらかをかくさずに、くいちがっていることを表示します。
about-reading-unknown = 情報がない項目は「まだ情報がない」と表示します。「設備がない」という意味ではありません。
about-reading-score = 場所に点数や順位はつけません。必要な設備は人によってちがうからです。
about-limits-title = このサイトでできないこと
about-limits-guarantee = 表示している情報は、現地の状態を保証するものではありません。大切な外出の前には、施設にたしかめてください。
about-limits-emergency = 道路の穴や落下物など、急いで対応が必要なことは、このサイトではなく、道路緊急ダイヤル（#9910）や自治体の窓口に知らせてください。
about-privacy-title = プライバシー
about-privacy-text = このサイトは、Cookie を使いません。利用者を追跡しません。いまの版には、利用者の登録や投稿の機能はありません。
about-open-title = オープンソース
about-open-text = satorom のプログラムは公開されており、だれでも確認し、改良に参加できます。

## Accessibility

accessibility-title = アクセシビリティ
accessibility-goal-title = めざしていること
accessibility-goal-text = このサイトは、JIS X 8341-3:2016 の適合レベル AA に準拠することを目標にしています。あわせて、WCAG 2.2 のレベル A と AA の達成基準も目標にしています。
accessibility-state-title = いまの状態
accessibility-state-text = このサイトは開発中です。JIS X 8341-3:2016 にもとづく試験はまだ行っておらず、準拠を表明していません。障害のある方による確認と、専門家による試験を、公開の前に行う予定です。
accessibility-done-title = 設計で配慮していること
accessibility-done-script = すべてのページを、JavaScript がなくても使えるようにつくっています。
accessibility-done-keyboard = リンクとフォームだけで構成し、キーボードだけで操作できるようにしています。
accessibility-done-structure = 見出し、ランドマーク、フォームのラベルを、支援技術に伝わるようにつけています。
accessibility-done-zoom = 文字を大きくしたときや、せまい画面でも、一列で読めるレイアウトにしています。
accessibility-done-color = 色だけで情報を伝えないようにしています。状態はかならず文字でも表示します。
accessibility-known-title = わかっている課題
accessibility-known-ruby = やさしい日本語のページのふりがなは、スクリーンリーダーによっては二重に読み上げられることがあります。
accessibility-known-map = 地図は外部のサイト（地理院地図）へのリンクです。このサイトの中に地図はありません。位置は住所と場所の説明でも表示しています。
accessibility-feedback-title = ご意見
accessibility-feedback-text = 使いにくいところがあれば、お知らせください。ソースコードのページで受けつけています。

## Errors

error-not-found-title = ページが見つかりません
error-not-found-text = このアドレスのページはありません。移動したか、なくなった可能性があります。
error-bad-request-title = このアドレスは正しくありません
error-bad-request-text = アドレスの一部を読みとれませんでした。場所の一覧からやりなおしてください。
error-unavailable-title = いまは表示できません
error-unavailable-text = サーバーで問題がおきました。しばらくしてから、もういちどおためしください。
error-home-link = ホームへ
