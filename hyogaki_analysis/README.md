# hyogaki_analysis

就職氷河期世代の実態を調べるための政府統計分析プログラム。

## 分析内容

- 複数CSVファイルの読み込み
- 年齢階級別の正規・非正規雇用者数の抽出
- 男性の年齢階級別非正規雇用率の算出

## 使用技術

- Rust
- csvクレート
- HashMap

## データ出典

総務省「令和4年就業構造基本調査」
全国編 人口・就業に関する統計表04000

https://www.e-stat.go.jp/dbview?sid=0004008157

e-Statから取得した列指向形式のCSVを、
UTF-8に変換して使用した。

本分析は上記統計を基に独自に集計したものである。

## 実行方法

CSVファイルをdata/raw/に配置する。

cargo run -p hyogaki_analysis