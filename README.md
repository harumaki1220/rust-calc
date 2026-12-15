# rust-calc

Rustで作った小さな電卓です。字句解析 → 構文解析 → 評価 の3段階で式を計算します。

## 動かし方

```sh
cargo run
```

```
> 1 + 2 * 3
7
> (1 + 2) * 3
9
> 100 - -100
200
> 3 / 0
エラー: DivisionByZero
```

空行か `exit` で終了します。

## テスト
```sh
cargo test
```

## 構成

| ファイル | 役割 |
| --- | --- |
| `src/calculator/lexer.rs` | 字句解析（文字列 → トークン列） |
| `src/calculator/parser.rs` | 構文解析（トークン列 → 構文木） |
| `src/calculator/eval.rs` | 評価（構文木 → 結果） |
| `src/main.rs` | REPL |
