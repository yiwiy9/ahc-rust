// (項目の番号, 値) ごとに固定の乱数を割り当て、選んだ項目の乱数を XOR する。
// SplitMix64 の出力変換で必要な項目だけを計算する。乱数表の事前確保は不要。
fn mix(x: u64) -> u64 {
    let x = x.wrapping_add(0x9e3779b97f4a7c15);
    let x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    let x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

pub fn key(slot: usize, value: usize) -> u64 {
    mix(mix(slot as u64) ^ value as u64)
}

pub fn hash(values: &[usize]) -> u64 {
    values
        .iter()
        .enumerate()
        .fold(0, |h, (i, &v)| h ^ key(i, v))
}

// 1項目を old から new に変更する。取り消すときは old と new を逆にする。
pub fn replace(hash: u64, slot: usize, old: usize, new: usize) -> u64 {
    hash ^ key(slot, old) ^ key(slot, new)
}
