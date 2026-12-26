// ビームの設定。重複排除は任意。元の貪欲は変更しなくてよい。
#[allow(dead_code)]
mod beam_config {
    #[allow(unused_imports)]
    use super::zobrist;
    use super::State;

    pub const WIDTH: usize = 100;
    pub const DEDUP: bool = false;
    pub const MAX_PER_HASH: usize = 1; // 同じ深さ・同じキーで残す上限

    // DEDUP を true にするとき、None を自分の State に合わせて置き換える。
    // 通常版の例     Some(|s| zobrist::hash(&s.last_held[..3]))
    // 配列が State の例     Some(|s| zobrist::hash(&s[..3]))
    // 差分更新する例     Some(|s| s.hash)
    pub const STATE_HASH: Option<fn(&State) -> u64> = None;

    // 設定漏れはコンパイル時に検出する。
    pub const ACTIVE_HASH: Option<fn(&State) -> u64> = if DEDUP {
        assert!(MAX_PER_HASH > 0, "MAX_PER_HASH は1以上を指定してください");
        Some(STATE_HASH.expect("DEDUP を使うには STATE_HASH に Some(|s| ...) を指定してください"))
    } else {
        None
    };
}

#[allow(dead_code)]
mod zobrist {
    include!("../framework/zobrist.rs");
}
