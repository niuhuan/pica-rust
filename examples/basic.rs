//! 交互式示例：登录，获取个人信息、头像、分类、列表、漫画详情和章节，并下载第一张图片。
//!
//! ```text
//! cargo run --example basic
//! cargo run --example basic -- path/to/config.json
//! ```
//!
//! 账号和密码在终端输入，不会从参数或环境变量读取。

use std::io::{self, Write};
use std::path::PathBuf;

use pica::{Client, Config, Sort, generate_app_uuid, generate_nonce};

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("出错: {err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/config.2.6.79.json")
        });
    let config = Config::from_file(&config_path)?;

    // 正式应用应在首次启动时生成 nonce 和 app_uuid 并保存，之后每次启动都复用。
    // 这里每次运行都重新生成，只在本次运行内使用。
    let nonce = generate_nonce()?;
    let app_uuid = generate_app_uuid()?;
    let client = Client::builder(config, nonce, app_uuid).build().await?;

    let username = prompt("账号: ")?;
    let password = read_password()?;
    client.login(username.trim(), &password).await?;
    drop(password);
    println!("登录成功");

    let profile = client.user_profile().await?;
    println!("用户: {} (等级 {})", profile.name, profile.level);
    if profile.avatar.path.is_empty() {
        println!("该账号没有设置头像");
    } else {
        let bytes = client
            .download_image(&profile.avatar.file_server, &profile.avatar.path)
            .await?;
        let path = save("pica_avatar", &bytes)?;
        println!("头像已保存: {} ({} 字节)", path.display(), bytes.len());
    }

    let categories = client.categories().await?;
    let category = categories
        .iter()
        .find(|c| c.active && !c.is_web)
        .ok_or("没有可用的分类")?;
    println!(
        "分类: 共 {} 个，使用「{}」",
        categories.len(),
        category.title
    );

    let comics = client
        .comics(
            Some(category.title.clone()),
            None,
            None,
            None,
            None,
            Sort::SORT_DEFAULT,
            1,
        )
        .await?;
    let comic = comics.docs.first().ok_or("该分类下没有漫画")?;
    println!(
        "列表: 第 1 页 {} 本，第一本是「{}」",
        comics.docs.len(),
        comic.title
    );

    let detail = client.comic_info(comic.id.clone()).await?;
    println!(
        "详情: 「{}」作者 {}，{} 话，{} 页",
        detail.title, detail.author, detail.eps_count, detail.pages_count
    );

    let eps = client.comic_eps(comic.id.clone(), 1).await?;
    let first_ep = eps
        .docs
        .iter()
        .min_by_key(|ep| ep.order)
        .ok_or("没有章节")?;
    println!("章节: 第一章是「{}」", first_ep.title);

    let pictures = client
        .comic_ep_pictures(comic.id.clone(), first_ep.order, 1)
        .await?;
    let first = pictures.docs.first().ok_or("第一章没有图片")?;
    let bytes = client
        .download_image(&first.media.file_server, &first.media.path)
        .await?;
    let path = save("pica_first_page", &bytes)?;
    println!(
        "第一张图片已保存: {} ({} 字节)",
        path.display(),
        bytes.len()
    );
    Ok(())
}

fn prompt(label: &str) -> io::Result<String> {
    print!("{label}");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line)
}

/// 读取密码，每输入一个字符显示一个 `*`。
fn read_password() -> io::Result<String> {
    print!("密码: ");
    io::stdout().flush()?;
    let config = rpassword::ConfigBuilder::new()
        .password_feedback_mask('*')
        .build();
    rpassword::read_password_with_config(config)
}

fn save(name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    let extension = match bytes {
        [0x89, b'P', b'N', b'G', ..] => "png",
        [b'G', b'I', b'F', ..] => "gif",
        [b'R', b'I', b'F', b'F', ..] => "webp",
        _ => "jpg",
    };
    let path = std::env::temp_dir().join(format!("{name}.{extension}"));
    std::fs::write(&path, bytes)?;
    Ok(path)
}
