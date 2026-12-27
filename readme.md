[Rust](https://www.rust-lang.org/) で競技プログラミングするときの環境。

- `cplib` ... 自作ライブラリ。1.89.0 (edition 2024) でコンパイルが通るはず。
- `external` ... 外部の crate 関連のもの。

# サイトごとの環境メモ

- AtCoder ... 1.89.0 (edition 2024) + proconio + itertools + いろいろ
  - 参考: [使用できる言語とライブラリの一覧 (2025-10)](https://img.atcoder.jp/file/language-update/2025-10/language-list.html)
- yukicoder ... 1.99.1 (edition 2024) + proconio + itertools + num + ac-library-rs
  - 参考: https://yukicoder.me/help/environments
- Codeforces ... 1.89.0 (edition 2024)
  - 参考: https://codeforces.com/blog/entry/121114
- Library Checker ... 1.94 (edition 2024)
  - 参考: https://judge.yosupo.jp/help
- Aizu Online Judge ... 1.79.0 (edition 2021)
  - こいつのせいで let chains とか使えないの嫌すぎなのでサポートを諦めます！
  - 参考: https://onlinejudge.u-aizu.ac.jp/system_info
