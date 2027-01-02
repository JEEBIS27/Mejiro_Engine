# Rust APIの使い方

[マニュアル一覧](README.md) · [エンジンの仕様](specification.md) · [組み込み](integration.md)

## 依存関係を追加する

Rust 1.88以降を使用します。次は利用側のプロジェクトと `Mejiro_Engine` が隣り合っている場合の `Cargo.toml` です。

```toml
[dependencies]
mejiro-engine = { path = "../Mejiro_Engine" }
```

クレート名は `mejiro-engine`、Rustコード内の名前は `mejiro_engine` です。
コアは `no_std` なので、RMKなどの組み込み側でも同じAPIを使用できます。
動詞・略語の登録・削除は[実行時の辞書編集](runtime-rules.md)を参照してください。
ひらがなからストロークを探すPC向けAPIは[逆引き](reverse-lookup.md)を参照してください。

## 変換を試す

次を `src/main.rs` に保存し、`cargo run` で実行します。

```rust
use mejiro_engine::{State, translate};

fn main() -> mejiro_engine::Result<()> {
    let initial = State::default();
    let first = translate("n-*", initial, true)?;
    assert_eq!(first.output.text.as_str(), "している");

    let second = translate("k-k", first.next, true)?;
    assert_eq!(second.output.text.as_str(), "のが");
    assert_eq!(initial, State::default());
    Ok(())
}
```

`translate(stroke, state, include_commands)` はプレビューです。引数の状態を変更せず、`Translation` を返します。
確定した入力に対してのみ `next` を次の入力の状態として採用します。
`include_commands = false` は、コマンド辞書を別に扱う辞書検索向けです。undo・繰り返しなどの制御要求は、このフラグにかかわらず `request` に分類されます。

| `Translation` のフィールド | 内容 |
| --- | --- |
| `output` | 文字列・キー操作・出力の文法分類 |
| `next` | 入力を確定した後の状態 |
| `request` | 通常出力、undo、繰り返し、モード変更の要求 |
| `dynamic_particle` | 旧版との互換用。両手の固定助詞表では `false` |

`request` が `Output` 以外の場合は、接続層で要求を処理します。
確定入力の履歴もエンジンに任せる場合は、次の `Session` を使います。

## IMEで固定語尾の活用形を扱う

`ime::analyze` が返す `Analysis::adjective_ending(index)` は、指定したセグメントがイ形容詞の固定語尾なら活用形を返します。`-SY`「しい」と `-SKIU`「い」は `Plain`、`-SI`・`-SIU`「しく」は `Continuative` です。右手追加音で活用すると、`-SYt`「しかった」は `Past`、`-SYnk`「しくなく」は `NegativeContinuative` になります。助詞が同じストロークにある場合も、活用情報は固定語尾のセグメントに付きます。通常の音入力や、助詞のセグメントでは `None` が返ります。

## IMEで語彙指定と後付けを扱う

変換中の読みを編集できるIMEでは、解析した打鍵を `postfix::advance_analyzed` に渡します。打鍵ごとのコマンド判定やユーザー辞書を反映した `ime::Analysis` をそのまま使えます。エンジンに打鍵の解析も任せる場合は `postfix::advance` を使います。

1. カーソルの直前に連続して編集できる述語があれば、前回の `Pending` を渡します。削除やカーソル移動で読みとの対応が切れたら破棄します。
2. `Update::replacement` があれば、前回の読みを `Replacement::text()` で置き換えます。末尾だけを書き換える場合は先頭の `common_bytes` バイトを残して `suffix()` を挿入します。容量エラー時は元の読みを保ちます。
3. 語彙ごとに変換する場合は、前後の `VerbInfo` を `Replacement::project` に渡します。`stroke_split` は打鍵の境界、`lexical_split` は独立して変換する語の境界です。「続けて／いる」は二打で一語、「話し／続ける」は二打で二語です。いずれも置換後の読みの先頭からのUTF-8バイト数です。
4. 次の打鍵に備えて `Update::pending` とその範囲を保存します。確定済みの接頭部分を除くときは `Pending::active()` を使い、変換範囲の途中で分割しないようにします。

| 辞書処理 | API |
| --- | --- |
| 原形と送り仮名の復元 | `lexical::Paradigm::from_emitted`、`lemma_parts`、`boundary` |
| 既存の辞書と活用種類の照合 | `lexical::DictionaryClass::evidence`、`Paradigm::accepts_lemma`。音便の裏付けが必要な場合だけ辞書を参照する関数を呼びます |
| 登録した原形からの語形生成 | `lexical::Registration::forms` |
| 活用後の表記の引き継ぎ | `Paradigm::reapply`。例として「効く→効かない」では「効」を保ち、「話す→放つ」では別の語彙を検索します |
| 略語・助詞・動詞・断定表現の表記制約 | `lexicon::Constraint::accepts` |

辞書ファイルの読み出し、辞書固有の品詞IDの変換、候補の順位付けと選択、選択履歴の保存は接続側で行います。

## セッションで入力とundoを扱う

次は、かなを直接保存する簡単な文字列ホストです。このホストではUnicodeスカラー値1個を1単位として削除できます。
IMEの削除方式を模擬するコードではありません。

```rust
use mejiro_engine::{EventKind, Session};

fn main() -> mejiro_engine::Result<()> {
    let mut session = Session::<20>::new();
    let mut document = String::new();

    let event = session.process("KA-")?;
    assert_eq!(event.kind, EventKind::Emit);
    assert!(event.output.operations().is_empty());
    document.push_str(event.output.text.as_str());
    if !event.output.is_empty() {
        if let Some(ticket) = event.ticket {
            let units = event.output.text.as_str().chars().count() as u32;
            session.acknowledge(ticket, units)?;
        }
    }
    assert_eq!(document, "か");

    let undo = session.process("-U")?;
    assert_eq!(undo.kind, EventKind::Undo);
    for _ in 0..undo.erase_units {
        document.pop();
    }
    assert!(document.is_empty());
    Ok(())
}
```

実際の接続層では、次の順番で処理します。

1. 確定したストロークに対して1回だけ `process` を呼びます。
2. `Emit` なら文字とキー操作を順番どおり出力します。
3. 空でない出力に `ticket` が付いていれば、実際に取り消せる単位を `acknowledge` に渡します。次の入力を処理する前に登録します。
4. `Undo` なら `erase_units` に従って削除します。`output` は再送しません。
5. `Control` なら文字を出力しません。

`ticket` がないイベントには登録しません。空の出力に付いた `ticket` はエンジン内で登録済みです。
IMEでは、送ったローマ字の文字数とBackspaceで消せる回数が一致するとは限りません。
外部編集や送信失敗で履歴の対応が失われたら `session.reset()` を呼びます。

## 文字とキー操作を順番に処理する

次は送信順を表示する実行例です。実際の接続層では `println!` を文字送信・キー送信に置き換えます。

```rust
use mejiro_engine::{State, translate};

fn main() -> mejiro_engine::Result<()> {
    let translated = translate("-TYI", State::default(), true)?;
    let output = translated.output;
    let text = output.text.as_str();
    let mut from = 0;
    for operation in output.operations() {
        let part = &text[from..operation.byte_offset];
        if !part.is_empty() {
            println!("text: {part}");
        }
        println!("key: {:?}", operation.key);
        from = operation.byte_offset;
    }
    if from < text.len() {
        println!("text: {}", &text[from..]);
    }
    Ok(())
}
```

出力は `text: （）`、続いて `key: Left` です。
同じバイト位置に複数の操作があれば、配列順に処理します。

## モードを選ぶ

```rust
use mejiro_engine::{Mode, Session};

fn main() -> mejiro_engine::Result<()> {
    let mut session = Session::<20>::new();
    session.set_typing_mode(Mode::Romaji)?;
    session.process("#-*")?;
    assert_eq!(session.state().mode, Mode::Romaji);
    assert_eq!(session.process("KA-")?.output.text.as_str(), "ka");
    Ok(())
}
```

`Mode::Jis` を選ぶ場合も同じです。`set_typing_mode(Mode::Kana)` はエラーになります。
促音の保留中に `#-*` を打つと、切り替え前の形式で「っ」を出す `Emit` イベントが返ります。プレビューでも `Request::ToggleTyping` に出力を伴います。保留中に直接 `set_typing_mode` で別の形式を選ぶと `InvalidState` が返るので、先に `#-*` を処理します。
上記は変換結果を調べる例です。実際に出力して履歴を使う場合は、送信後に削除単位も登録します。

## そのほかの操作

| API | 用途 |
| --- | --- |
| `session.state()` | 現在の文法・母音・モード・促音を取得 |
| `state.last_vowel()` / `state.pending_sokuon()` | 母音と促音の状態を取得 |
| `session.history_len()` | 保持している履歴件数を取得 |
| `session.process_override(text)` | 接続先の辞書で得た文字列を出力モード変換し、履歴に含める |
| `session.reset()` | 文脈と履歴をリセット。モードは保持 |

`-U` は履歴がある場合は登録済みの削除単位を返し、履歴が空の場合は2文字分の削除を返します。接続先で `EventKind::Undo` の `erase_units` を実際の削除操作へ変換してください。

`process_override` は文字列を受け取り、Ploverの書式命令は解釈しません。
出力の文法分類を `Unknown` として扱います。undoで置換前の文法状態に戻れます。
旧マクロAPIの互換動作は[接続先向けの互換性情報](recording.md)を参照してください。

[容量・エラーの仕様](specification.md#容量とエラー) · [仕様・使用例](examples.md) · [C API](c-api.md)
