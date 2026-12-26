use crate::problem::{Input, Output, TYPES};

pub fn validate_output(input: &Input, output: &Output) -> Result<(), String> {
    if output.schedule.len() != input.days {
        return Err(format!(
            "expected {} days, got {}",
            input.days,
            output.schedule.len()
        ));
    }
    if output.schedule.iter().any(|&contest| contest >= TYPES) {
        return Err("contest type is out of range".to_string());
    }
    Ok(())
}

// 公式得点は0で丸められるので、探索では丸める前の値を比較する。
pub fn calculate_value(input: &Input, output: &Output) -> i64 {
    let mut last_held = [0; TYPES];
    let mut value = 0;
    for (index, &contest) in output.schedule.iter().enumerate() {
        let day = index + 1;
        value += input.satisfaction[index][contest];
        last_held[contest] = day;
        for (kind, &last) in last_held.iter().enumerate() {
            value -= input.decay[kind] * (day - last) as i64;
        }
    }
    value
}

// 公式toolsと同じ得点。提出用の完成解を検算するときに使う。
pub fn calculate_score(input: &Input, output: &Output) -> i64 {
    (1_000_000 + calculate_value(input, output)).max(0)
}
