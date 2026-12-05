use rosu_v2::prelude::*;
use serde::Serialize;
use crate::load_conf::AppConfig;
use std::fs;

#[derive(Debug, Serialize)]
pub struct UserData {
    pub username: String,
    pub usermode: GameMode,
    pub country: String,
    pub avatar_url: String,
    pub rank: Rank,
    pub pp: Option<f32>,
    pub level: Option<f32>,
    pub best_score_list: Vec<Score>,
}

#[derive(Debug, Serialize)]
pub struct Rank {
    pub global_rank: Option<u32>,
    pub country_rank: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct Score {
    pub rank: String,
    pub chart_name: String,
    pub beatmap_id: u32,
    pub difficulty_name: String,
    pub star_rating: f32,
    pub score: u64,
    pub accuracy: f32,
    pub pp: Option<f32>,
    pub mods: Vec<String>,
    pub date: String,
}

pub async fn get_data(config: &AppConfig) -> Result<(), String> {
    let client_id = config
        .session
        .client_id
        .filter(|&id| id != 0)
        .ok_or("client_id 未配置")?;

    let client_secret = config
        .session
        .client_secret
        .as_ref()
        .ok_or("client_secret 未配置")?;

    let username = config
        .user
        .username
        .as_ref()
        .ok_or("username 未配置")?;

    let osu = Osu::new(client_id, client_secret)
        .await
        .map_err(|e| format!("无法创建 osu! API 客户端: {}", e))?;

    let user_info = osu
        .user(username)
        .await
        .map_err(|e| format!("无法获取用户信息: {}", e))?;
    
    let user_mode = config.user.mode.unwrap_or(GameMode::Osu);

    let limit = config.user.best_limit.unwrap_or(20) as usize;

    let scores = osu
        .user_scores(username)
        .mode(config.user.mode.unwrap_or(GameMode::Osu))
        .best()
        .limit(limit)
        .await
        .map_err(|e| format!("无法获取用户最佳成绩: {}", e))?;

    let mut best_score_list: Vec<Score> = Vec::new();

    for score in scores.iter() {
        // artist / title 从 mapset 取，不是 map
        let chart_name = if let Some(ms) = &score.mapset {
            format!("{} - {}", ms.artist, ms.title)
        } else {
            "Unknown - Unknown".to_string()
        };

        let beatmap_id = score.map_id; // Score 自带 map_id

        // 难度名 / 星级从 map 取
        let (difficulty_name, star_rating) = if let Some(b) = &score.map {
            (
                b.version.clone(), // String，直接 clone
                b.stars as f32,    // 已是 f32，不是 Option，去掉 unwrap_or
            )
        } else {
            ("Unknown".to_string(), 0.0)
        };

        let rank = score.grade.to_string();
        let score_value = score.score as u64; // u32 -> u64
        let pp = score.pp;                    // Option<f32>
        let accuracy = score.accuracy;        // 已是 f32

        let mods: Vec<String> = score.mods.iter().map(|m| format!("{:?}", m)).collect();

        // ended_at 是 OffsetDateTime，实现了 Display，直接 to_string()
        // 避免引入未链接的 time crate
        let date = score.ended_at.to_string();

        best_score_list.push(Score {
            rank,
            chart_name,
            beatmap_id,
            difficulty_name,
            star_rating,
            score: score_value,
            accuracy,
            pp,
            mods,
            date,
        });
    }

    let data = UserData {
        username: user_info.username.to_string(),
        usermode: user_mode,
        country: user_info.country_code.to_string(),
        avatar_url: user_info.avatar_url.clone(),
        rank: Rank {
            global_rank: user_info
                .statistics
                .as_ref()
                .and_then(|s| s.global_rank),
            country_rank: user_info
                .statistics
                .as_ref()
                .and_then(|s| s.country_rank),
        },
        pp: user_info.statistics.as_ref().map(|s| s.pp),
        level: user_info
            .statistics
            .as_ref()
            .map(|s| s.level.current as f32),
        best_score_list,
    };

    let mut data_path = dirs::config_dir().ok_or("无法找到系统配置目录")?;
    data_path.push("osu-desktop");
    data_path.push("data");

    fs::create_dir_all(&data_path).map_err(|e| format!("创建 data 目录失败: {e}"))?;

    data_path.push("data.json");

    let json_str =
        serde_json::to_string_pretty(&data).map_err(|e| format!("JSON 序列化失败: {e}"))?;

    fs::write(&data_path, json_str).map_err(|e| format!("写入 data.json 失败: {e}"))?;

    println!("数据已保存到: {:?}", data_path);
    Ok(())
}

pub fn load_local_data() -> Result<serde_json::Value, String> {
    let mut data_path = dirs::config_dir().ok_or("无法找到系统配置目录")?;
    data_path.push("osu-desktop");
    data_path.push("data");
    data_path.push("data.json");

    let content = fs::read_to_string(&data_path)
        .map_err(|e| format!("读取文件失败: {e}"))?;

    let data: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| format!("JSON 解析失败: {e}"))?;

    Ok(data)
}

