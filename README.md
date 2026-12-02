# Osu-Desktop

> 在桌面上面显示Osu的玩家信息
> 
> 包括:
- 名字
- 头像
- 所在国家
- 全球排名和全国排名
- pp总分
- acc 准度
- 最好前几的游玩记录

# 架构

osu-core/ 这里是核心用于加载配置文件和拉去Osu玩家信息

- load_conf.rs 读取配置
- get_data.rs  获取数据
- lib.rs       导入

osu-cli/

- main.rs      CLI版

# 进度
[X] 配置文件和拉去信息

[X] 终端CLI(可用命令fetch获取, info显示)

[ ] 桌面UI(可以显示在屏幕上面, 可以读取配置文件)

[ ] CIL完善(

      - 新增set方便设置命令
      - histroy查看历史游玩
      - 谱面的命令配置文件)

[ ] 桌面UI完善(新增可自定义的动画脚本, 和支持css)

# 关于发布

因为处于刚刚开发的阶段所以这里不发布

## 编译运行

```bash
git clone https://github.com/alittleshark-dev/osu-desktop.git
cd osu-desktop
cargo releases --bulid
```

# 在开始之前需要这样配置

osu.ppy.sh的设置里面

找到开放授权

点击新建OAuth应用

然后随意起一个名字比如osu-cli

点击注册然后就会得到一个客户端ID和一个客户端密钥
(密钥和ID只会在第一次创建显示一次请务必保管好)

接着在.config/osu-desktop/config.toml

写入以下配置

```toml
[session]
client_id = 你的客户端ID
client_secret = "你的客户端密钥"
```

# 如何使用

```bash
osu info   # 获取从本地data.json信息
osu fetch  # 会拉去玩家的信息到data.json
osu --help # 显示帮助
```
