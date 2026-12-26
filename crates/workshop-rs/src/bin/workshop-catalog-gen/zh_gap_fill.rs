use std::collections::HashSet;

// Verbatim zh-CN client strings exported from game build 2.26.0.1.156318N via
// OWLib DataTool (`--language zhCN --rcn`), cross-checked against en-US texts.
pub(crate) const ZH_CLIENT_GAP_FILL: &[(&str, Option<usize>, &str)] = &[
    (
        "__forPlayerVariable__",
        Some(0),
        "在此循环中改变此玩家的变量。如果指定了多个玩家，则使用第一个玩家。",
    ),
    (
        "__forPlayerVariable__",
        Some(1),
        "此变量将在循环（执行）过程中被修改。循环开始时将其设为初始值，直到控制变量达到或超过终止值时循环结束。",
    ),
    (
        "__forPlayerVariable__",
        Some(2),
        "当循环开始时，将控制变量设为此变量。",
    ),
    (
        "__forPlayerVariable__",
        Some(3),
        "如果控制变量的值达到或超过此值，则退出循环，并跳转至End行动后的下一个行动继续执行。考察控制变量是否超过此值时，会根据步长值是正是负进行判断。如果控制变量在循环开始时已经达到或超过此值，则立即退出循环。",
    ),
    (
        "__forPlayerVariable__",
        Some(4),
        "当达到End行动时，将此值加到控制变量上。如果此改动使控制变量达到或超过终止值，则退出循环，跳转执行End行动后的下一个行动。否则继续循环，并跳转至For行动后的下一个行动开始执行。",
    ),
    ("compare", Some(1), "指定比较操作。"),
    (
        "destroyAllProgressBarHudText",
        None,
        "消除由“创建进度条HUD文本”动作所创建的所有进度条HUD文本。",
    ),
    (
        "destroyAllProgressBarInWorldText",
        None,
        "消除由“创建进度条地图文本”动作所创建的所有进度条地图文本。",
    ),
    (
        "getNumberOfTextIds",
        None,
        "由“创建HUD文本”、“创建地图文本”、“创建进度条HUD文本”或“创建进度条地图文本”动作启动的文本副本的当前数量。",
    ),
    ("getPlayersInViewAngle", Some(0), "检测此名玩家的视野。"),
    (
        "getSpawnPoints",
        None,
        "队伍或比赛中激活的重生点，以实体数组的形式提供。",
    ),
    ("getSpawnPoints", Some(0), "获取此队伍的重生点。"),
    (
        "ifThenElse",
        None,
        "如果If后面的条件为真，则结果为Then后面的值；否则结果为Else后面的值。",
    ),
    (
        "ifThenElse",
        Some(0),
        "如果此条件为真，则结果为Then后面的值；否则结果为Else后面的值。",
    ),
    ("ifThenElse", Some(1), "如果条件为真，则结果是这个值。"),
    ("ifThenElse", Some(2), "如果条件不为真，则结果是这个值。"),
    ("raycastHitPlayer", Some(2), "哪些玩家可以被射线击中。"),
    (
        "raycastHitPlayer",
        Some(3),
        "射线不会击中的玩家。此列表将优先于“包括玩家”。",
    ),
    (
        "raycastHitPlayer",
        Some(4),
        "玩家拥有的物体（如屏障或炮台）是否包括在射线中。",
    ),
    (
        "startGameMode",
        None,
        "开始游戏模式。若游戏已在进行中，此动作不会生效。",
    ),
];

pub(crate) fn fill(
    id: &str,
    position: Option<usize>,
    used: &mut HashSet<(&'static str, Option<usize>)>,
) -> Option<String> {
    ZH_CLIENT_GAP_FILL
        .iter()
        .find(|(rule_id, rule_position, _)| rule_id == &id && rule_position == &position)
        .map(|(rule_id, rule_position, text)| {
            used.insert((*rule_id, *rule_position));
            (*text).to_string()
        })
}

pub(crate) fn check_used(used: &HashSet<(&'static str, Option<usize>)>) -> Result<(), String> {
    for (rule_id, position, _) in ZH_CLIENT_GAP_FILL {
        if !used.contains(&(*rule_id, *position)) {
            return Err(format!(
                "stale zh-CN client gap fill for '{rule_id}'{}: position is no longer an uncovered source gap",
                position.map_or_else(String::new, |p| format!(" params[{p}]"))
            ));
        }
    }
    Ok(())
}
