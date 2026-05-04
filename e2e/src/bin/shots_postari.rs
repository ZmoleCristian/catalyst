use std::process::{Child, Command, Stdio};
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use fantoccini::{ClientBuilder, Locator};
use serde_json::json;
use tokio::time::timeout;

const SERVER_URL: &str = "http://127.0.0.1:8000";
const DRIVER_PORT: u16 = 4446;
const PASSWORD: &str = "S3cure!Pass-word";
const SHOT_DIR: &str = "/tmp/shots-postari";

#[tokio::main]
async fn main() -> Result<()> {
    std::fs::create_dir_all(SHOT_DIR)?;
    let mut driver = spawn_driver()?;
    let result = run().await;
    let _ = driver.kill();
    let _ = driver.wait();
    result
}

fn spawn_driver() -> Result<Child> {
    eprintln!("[shots-postari] geckodriver port {DRIVER_PORT}");
    let child = Command::new("geckodriver")
        .args(["--port", &DRIVER_PORT.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("spawn geckodriver — install via pacman -S geckodriver")?;
    std::thread::sleep(Duration::from_millis(900));
    Ok(child)
}

async fn run() -> Result<()> {
    timeout(Duration::from_secs(60), wait_for_server())
        .await
        .map_err(|_| anyhow!("server never up at /api/healthz"))??;
    eprintln!("[shots-postari] server up");

    let mut caps = serde_json::Map::new();
    caps.insert(
        "moz:firefoxOptions".to_string(),
        json!({
            "args": ["-headless", "--width=1440", "--height=900"],
        }),
    );
    let driver_url = format!("http://127.0.0.1:{DRIVER_PORT}");
    let client = ClientBuilder::native()
        .capabilities(caps)
        .connect(&driver_url)
        .await
        .context("connect geckodriver")?;
    client.set_window_size(1440, 900).await?;

    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis();
    let email = format!("shotpostari+{suffix}@catablast.test");

    register_via_api(&email).await?;
    seed_postari_rows(&email, 3).await?;
    set_session_cookie(&client, &email).await?;

    shot_tall(&client, "/postari", "10_postari_list").await?;
    shot_tall(&client, "/postari/new", "11_postari_new").await?;
    fill_postari_create(&client, "First post from screenshot").await?;
    shot_at(&client, "12_postari_create_filled").await?;

    shot_tall(&client, "/postari/1", "13_postari_detail").await?;
    shot(&client, "/postari/1?dialog=confirm_delete", "14_postari_delete_confirm").await?;
    shot_tall(&client, "/postari/1/edit", "15_postari_edit").await?;
    shot_tall(&client, "/admin", "16_admin_with_postari").await?;
    shot_tall(&client, "/dashboard", "17_dashboard").await?;

    let _ = client.close().await;
    eprintln!("[shots-postari] done — {SHOT_DIR}/");
    Ok(())
}

async fn wait_for_server() -> Result<()> {
    let c = reqwest::Client::builder().timeout(Duration::from_secs(2)).build()?;
    loop {
        if let Ok(r) = c.get(format!("{SERVER_URL}/api/healthz")).send().await {
            if r.status().is_success() {
                return Ok(());
            }
        }
        tokio::time::sleep(Duration::from_millis(400)).await;
    }
}

async fn shot(client: &fantoccini::Client, path: &str, name: &str) -> Result<()> {
    eprintln!("[shots-postari] GET {path}");
    client.goto(&format!("{SERVER_URL}{path}")).await?;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    shot_at(client, name).await
}

async fn shot_tall(client: &fantoccini::Client, path: &str, name: &str) -> Result<()> {
    eprintln!("[shots-postari] tall GET {path}");
    client.goto(&format!("{SERVER_URL}{path}")).await?;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let height = client
        .execute("return Math.max(document.body.scrollHeight, document.documentElement.scrollHeight)", vec![])
        .await?
        .as_u64()
        .unwrap_or(2400);
    let h = height.clamp(900, 12000) as u32;
    client.set_window_size(1440, h).await?;
    tokio::time::sleep(Duration::from_millis(500)).await;
    shot_at(client, name).await?;
    client.set_window_size(1440, 900).await?;
    Ok(())
}

async fn shot_at(client: &fantoccini::Client, name: &str) -> Result<()> {
    let bytes = client.screenshot().await?;
    let p = format!("{SHOT_DIR}/{name}.png");
    std::fs::write(&p, bytes)?;
    eprintln!("[shots-postari] wrote {p}");
    Ok(())
}

async fn fill_postari_create(client: &fantoccini::Client, title: &str) -> Result<()> {
    client.wait().for_element(Locator::Css("form")).await?;
    let inputs = client.find_all(Locator::Css("input[type=text], input:not([type])")).await?;
    if inputs.is_empty() {
        bail!("no text inputs found on /postari/new form");
    }
    inputs[0].clone().send_keys(title).await?;
    let numbers = client.find_all(Locator::Css("input[inputmode=numeric], input[type=number]")).await?;
    if !numbers.is_empty() {
        numbers[0].clone().send_keys("1").await?;
    }
    Ok(())
}

async fn register_via_api(email: &str) -> Result<()> {
    let c = reqwest::Client::builder().timeout(Duration::from_secs(5)).build()?;
    let r = c
        .post(format!("{SERVER_URL}/api/auth/register"))
        .json(&json!({"email": email, "password": PASSWORD}))
        .send()
        .await?;
    if !r.status().is_success() {
        let s = r.status();
        let body = r.text().await.unwrap_or_default();
        bail!("api register failed: {} body={}", s, body);
    }
    Ok(())
}

async fn seed_postari_rows(email: &str, n: usize) -> Result<()> {
    let jar = std::sync::Arc::new(reqwest::cookie::Jar::default());
    let c = reqwest::Client::builder()
        .cookie_provider(jar)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .build()?;
    let r = c
        .post(format!("{SERVER_URL}/api/auth/login"))
        .json(&json!({"email": email, "password": PASSWORD}))
        .send()
        .await?;
    if !r.status().is_success() {
        bail!("api login (for seeding) failed: {}", r.status());
    }
    let me = c.get(format!("{SERVER_URL}/api/auth/me")).send().await?;
    let me_json: serde_json::Value = me.json().await?;
    let user_id = me_json
        .get("user_id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| anyhow!("no user_id in /api/auth/me response"))?;

    for i in 1..=n {
        let title = format!("Sample postari #{i} — fresh from the seed");
        let resp = c
            .post(format!("{SERVER_URL}/api/postari"))
            .json(&json!({"title": title, "user_id": user_id}))
            .send()
            .await?;
        if !resp.status().is_success() {
            let s = resp.status();
            let body = resp.text().await.unwrap_or_default();
            eprintln!("[shots-postari] WARN seed {i} failed: {s} body={body}");
        }
    }
    Ok(())
}

async fn set_session_cookie(client: &fantoccini::Client, email: &str) -> Result<()> {
    let jar = std::sync::Arc::new(reqwest::cookie::Jar::default());
    let c = reqwest::Client::builder()
        .cookie_provider(jar.clone())
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .build()?;
    let r = c
        .post(format!("{SERVER_URL}/api/auth/login"))
        .json(&json!({"email": email, "password": PASSWORD}))
        .send()
        .await?;
    if !r.status().is_success() {
        let s = r.status();
        let body = r.text().await.unwrap_or_default();
        bail!("api login (cookie pickup) failed: {} body={}", s, body);
    }
    let set_cookie_headers: Vec<_> = r
        .headers()
        .get_all("set-cookie")
        .into_iter()
        .filter_map(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .collect();
    if set_cookie_headers.is_empty() {
        bail!("api login returned no set-cookie header");
    }
    client.goto(SERVER_URL).await?;
    for raw in &set_cookie_headers {
        if let Some(cookie_pair) = raw.split(';').next() {
            if let Some((name, value)) = cookie_pair.split_once('=') {
                client
                    .execute(
                        &format!("document.cookie = '{}={};path=/';return null;", name.trim(), value.trim()),
                        vec![],
                    )
                    .await?;
            }
        }
    }
    Ok(())
}
