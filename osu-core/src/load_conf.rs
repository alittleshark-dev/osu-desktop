use rosu_v2::model::GameMode;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Default)]
pub struct AppConfig {
    #[serde(default)]
    pub session: SessionConfig,
    #[serde(default)]
    pub user: UserConfig,
    #[serde(default)]
    pub layout: LayoutConfig,
    #[serde(default)]
    pub size: SizeConfig,
}

#[derive(Debug, Deserialize, Default)]
pub struct SessionConfig {
    pub client_id: Option<u64>,
    pub client_secret: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct UserConfig {
    /// 要查询的用户名
    pub username: Option<String>,
    /// 选择模式
    pub mode: Option<GameMode>,
    /// 是否显示排名信息
    pub show_rank: Option<bool>,
    pub show_pp: Option<bool>,
    pub show_level: Option<bool>,
    pub show_avatar: Option<bool>,
    pub show_country: Option<bool>,
    pub show_best_score_list: Option<bool>,
    /// best_limit ，用于过滤最近游玩
    pub best_limit: Option<u32>,
}

#[derive(Debug, Deserialize, Default)]
pub struct LayoutConfig {
    pub top: Option<i32>,
    pub right: Option<i32>,
    pub bottom: Option<i32>,
    pub left: Option<i32>,
}

#[derive(Debug, Deserialize, Default)]
pub struct SizeConfig {
    pub width: Option<i32>,
    pub height: Option<i32>,
}

pub fn get_config_path() -> PathBuf {
    let mut path = dirs::config_dir().expect("无法找到配置目录");
    path.push("osu-desktop");
    path.push("config.toml");
    path
}

pub fn load_or_create_config() -> AppConfig {
    let config_path = get_config_path();

    // 目录不存在就建
    if let Some(parent) = config_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    // 文件不存在就写模板
    if !config_path.exists() {
        let default_toml = r#"[session]
# 请填入你的 client_id
client_id = 0
# 建议用环境变量 OSU_CLIENT_SECRET，不要写在这里
client_secret = ""

[user]
# 要查询的用户名
username = ""
# "osu" (戳泡泡), "taiko" (太鼓), "catch" (抓水果), "mania" (4567K)
mode = "osu"
# 控制开关
show_rank = true
# 显示总pp分
show_pp = true

# 显示等级
show_level = true

# 显示头像
show_avatar = true

# 显示国家信息
show_country = true

# 控制是否显示最近游玩列表
show_best_score_list = true

# best_limit ，用于过滤最近游玩, 不填则使用默认 20
best_limit = 20

[layout]
top = 10
right = 10
bottom = 10
left = 10

[size]
width = 800
height = 600
"#;
        let _ = fs::write(&config_path, default_toml);
        println!("已创建默认配置文件: {:?}", config_path);
    }

    // 读取并解析
    match fs::read_to_string(&config_path) {
        Ok(content) => match toml::from_str(&content) {
            Ok(config) => config,
            Err(e) => {
                eprintln!("配置文件解析失败，使用默认配置: {e}");
                AppConfig::default()
            }
        },
        Err(e) => {
            eprintln!("读取配置文件失败: {e}");
            AppConfig::default()
        }
    }
}
