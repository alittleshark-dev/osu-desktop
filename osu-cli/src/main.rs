use clap::{Parser, Subcommand};
use osu_core::load_conf::load_or_create_config;
use osu_core::get_data::{get_data, load_local_data};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[derive(Parser)]
#[command(name = "osu", version, about = "osu! 命令行助手")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 从 API 拉取最新数据并保存到本地
    Fetch,
    /// 显示本地缓存的个人概览
    Info,
}

fn pad(s: &str, width: usize) -> String {
    let w = s.width();
    if w >= width {
        let mut out = String::new();
        let mut cur = 0;
        for ch in s.chars() {
            let cw = ch.width().unwrap_or(0);
            if cur + cw + 1 > width {
                break;
            }
            out.push(ch);
            cur += cw;
        }
        out.push('.');
        for _ in (cur + 1)..width {
            out.push(' ');
        }
        out
    } else {
        let mut out = s.to_string();
        for _ in w..width {
            out.push(' ');
        }
        out
    }
}

const MOD_TABLE: &[(&str, &str)] = &[
    ("Easy", "EZ"),
    ("NoFail", "NF"),
    ("HalfTime", "HT"),
    ("HardRock", "HR"),
    ("SuddenDeath", "SD"),
    ("Perfect", "PF"),
    ("DoubleTime", "DT"),
    ("Nightcore", "NC"),
    ("Hidden", "HD"),
    ("FadeIn", "FI"),
    ("Flashlight", "FL"),
    ("Relax", "RL"),
    ("Autopilot", "AP"),
    ("SpunOut", "SO"),
    ("Coop", "CP"),
    ("Mirror", "MR"),
    ("Random", "RD"),
    ("Auto", "AT"),
    ("Cinema", "CM"),
    ("ScoreV2", "SV2"),
    ("TargetPractice", "TP"),
    ("Traceable", "TC"),
    ("KeyCount9", "9K"),
    ("KeyCount8", "8K"),
    ("KeyCount7", "7K"),
    ("KeyCount6", "6K"),
    ("KeyCount5", "5K"),
    ("KeyCount4", "4K"),
    ("KeyCount3", "3K"),
    ("KeyCount2", "2K"),
    ("KeyCount1", "1K"),
    ("Osu", ""),
    ("Taiko", ""),
    ("Catch", ""),
    ("Mania", ""),
];

fn parse_mods(mods: Option<&Vec<serde_json::Value>>) -> String {
    let mods = match mods {
        Some(m) if !m.is_empty() => m,
        _ => return "-".to_string(),
    };

    let mut out: Vec<&str> = Vec::new();

    for m in mods {
        let s = match m.as_str() {
            Some(s) => s,
            None => continue,
        };

        // 在表里找第一个能匹配当前 mod 字符串的前缀
        let tag = MOD_TABLE
            .iter()
            .find(|(prefix, _)| s.starts_with(prefix))
            .map(|(_, abbr)| *abbr)
            .unwrap_or("");

        // 空字符串表示"不显示"（如 Osu/Taiko 模式标记）
        if tag.is_empty() {
            continue;
        }
        if !out.contains(&tag) {
            out.push(tag);
        }
    }

    if out.is_empty() {
        "-".to_string()
    } else {
        out.join("+")
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let config = load_or_create_config();

    match cli.command {
        Commands::Fetch => {
            match get_data(&config).await {
                Ok(_) => println!("数据获取并保存成功"),
                Err(e) => eprintln!("获取数据失败: {}", e),
            }
        }
        Commands::Info => {
            let result = load_local_data();
            match result {
                Ok(data) => {
                    let u = &config.user;
                    let name = u.username.as_deref().unwrap_or("N/A");
                    println!("Username : {}", name);

                    let mode = data.get("usermode");

                    let mode_display = match mode {
                        // 哪天突然修好了这里就不用改了
                        Some(v) if v.is_string() => match v.as_str().unwrap_or("") {
                            "osu" => "osu!std",
                            "taiko" => "osu!taiko",
                            "catch" => "osu!catch",
                            "mania" => "osu!mania",
                            other => other,
                        },
                        // 修好了哪天说不定又变成数字了
                        Some(v) if v.is_number() => match v.as_u64().unwrap_or(0) {
                            0 => "osu!std",
                            1 => "osu!taiko",
                            2 => "osu!catch",
                            3 => "osu!mania",
                            _ => "unknown",
                        },
                        _ => "unknown",
                    };
                    
                    println!("Mode     : {}", mode_display);
                    
                    if u.show_country.unwrap_or(true) {
                        let country = data
                            .get("country")
                            .and_then(|v| v.as_str())
                            .unwrap_or("N/A");
                        println!("Country  : {}", country);
                    }

                    if u.show_avatar.unwrap_or(false) {
                        let avatar = data
                            .get("avatar_url")
                            .and_then(|v| v.as_str())
                            .unwrap_or("N/A");
                        println!("Avatar   : {}", avatar);
                    }

                    if u.show_pp.unwrap_or(true) {
                        let pp = data.get("pp").and_then(|v| v.as_f64()).unwrap_or(0.0);
                        println!("PP       : {:.2}", pp);
                    }

                    if u.show_level.unwrap_or(true) {
                        let level = data.get("level").and_then(|v| v.as_f64()).unwrap_or(0.0);
                        println!("Level    : {:.2}", level);
                    }

                    if u.show_rank.unwrap_or(true) {
                        let global = data
                            .get("rank")
                            .and_then(|r| r.get("global_rank"))
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0);
                        let country_rank = data
                            .get("rank")
                            .and_then(|r| r.get("country_rank"))
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0);
                        println!("Rank     : #{} Global / #{} Country", global, country_rank);
                    }

                    if u.show_best_score_list.unwrap_or(true) {
                        println!("\n--- Top Best Scores ---");
                        let scores_opt = data.get("best_score_list").and_then(|v| v.as_array());
                        if let Some(scores) = scores_opt {
                            for (i, s) in scores.iter().enumerate() {
                                let rank = s.get("rank").and_then(|v| v.as_str()).unwrap_or("?");
                                let title = s
                                    .get("chart_name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("?");
                                let difficulty = s
                                    .get("difficulty_name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("?");
                                let stars = s
                                    .get("star_rating")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(0.0);
                                let acc = s
                                    .get("accuracy")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(0.0);
                                let pp = s.get("pp").and_then(|v| v.as_f64()).unwrap_or(0.0);
                                let mods = parse_mods(s.get("mods").and_then(|v| v.as_array()));

                                println!(
                                    " {:>3} {:<4} {} {:<22} {:<7} {:>5} {:>7} {:>7}",
                                    i + 1,
                                    rank,
                                    pad(title, 38),
                                    pad(difficulty, 22),
                                    mods,
                                    format!("{:.2}*", stars),
                                    format!("{:.2}%", acc),
                                    format!("{:.1}", pp),
                                );
                            }
                        } else {
                            println!("  (无 best 数据)");
                        }
                    }
                }
                Err(e) => {
                        eprintln!("读取本地数据失败: {}", e);
                }
            }
        }
    }
}
