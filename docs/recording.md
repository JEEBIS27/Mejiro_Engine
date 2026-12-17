# 旧マクロAPIの互換性

エンジンはマクロの記録・停止・再生を行いません。`#-*` は出力モードを切り替えます。記録開始や再生に使っていた打鍵には通常の変換規則が適用され、単独の `#n-*` は「している」になります。直前の出力の繰り返しには `#` または `#-` を使います。

## Rust

旧7枠の `Session::recording` は `Some(false)` を返し、`recorded` と `recorded_external` は空の内容を返します。範囲外の番号には `None` を返します。`record_external` はHIDイベントの形式を検証し、入力を保存しません。`replayed_external` は常に空で、`abort_recordings` は状態を変更しません。

## C

`mejiro_core_session_record_external` は入力を検証するだけです。`mejiro_core_session_replayed_external` は有効なセッションに対して0件を返し、出力先に書き込みません。`mejiro_core_session_abort_recordings` は有効なセッションに対して0を返します。

セッションには記録用の領域がありません。メモリのサイズとアライメントは、リンクするライブラリの `mejiro_core_session_size()` と `mejiro_core_session_align()` で取得してください。
