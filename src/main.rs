use std::fs;
use std::time::Duration;
use thirtyfour::common::capabilities::chrome::ChromeCapabilities;
use thirtyfour::common::capabilities::chromium::ChromiumLikeCapabilities;
use thirtyfour::common::cookie::Cookie;
use thirtyfour::prelude::*;

const HEADLESS: bool = false;
const SEND_AT: &str = "00:01";
const MESSAGE: &str = "Streak";
const COOKIES_PATH: &str = "src/cookies.json";
const LIST_PATH: &str = "src/list.txt";
const DRIVER_URL: &str = "http://localhost:9515";
const PAGE_WAIT: u64 = 5;
const RETRY_WAIT: u64 = 5;
const MAX_RETRIES: u32 = 3;

async fn apply_cookies(driver: &WebDriver, cookies: &[serde_json::Value]) -> WebDriverResult<()> {
    driver.goto("https://www.tiktok.com").await?;
    for c in cookies {
        let name = c["name"].as_str().unwrap_or("");
        let value = c["value"].as_str().unwrap_or("");
        if name.is_empty() {
            continue;
        }

        let mut cookie = Cookie::new(name, value);
        if let Some(d) = c["domain"].as_str() {
            cookie.set_domain(d.trim_start_matches('.').to_string());
        }
        cookie.set_path(c["path"].as_str().unwrap_or("/"));

        let _ = driver.add_cookie(cookie).await;
    }
    Ok(())
}

async fn send_streak(
    driver: &mut WebDriver,
    caps: &ChromeCapabilities,
    cookies: &[serde_json::Value],
    username: &str,
) -> WebDriverResult<bool> {
    let mut tries = 0;
    loop {
        driver
            .goto(format!("https://www.tiktok.com/@{}", username))
            .await?;
        tokio::time::sleep(Duration::from_secs(PAGE_WAIT)).await;

        let captcha = driver
            .query(By::Css("div[class*='captcha'], div[id*='captcha']"))
            .nowait()
            .exists()
            .await?;
        if captcha {
            tries += 1;
            if tries >= MAX_RETRIES {
                return Ok(false);
            }
            let _ = driver.clone().quit().await;
            *driver = WebDriver::new(DRIVER_URL, caps.clone()).await?;
            apply_cookies(driver, cookies).await?;
            tokio::time::sleep(Duration::from_secs(RETRY_WAIT)).await;
            continue;
        }

        let a = driver
            .query(By::Css("button[data-e2e='message-button']"))
            .single()
            .await?;
        a.click().await?;

        let a = driver
            .query(By::Css("div[data-e2e='message-input-area'] [contenteditable='true'], div[data-e2e='message-input-area'] textarea, div[data-e2e='message-input-area'] input"))
            .single()
            .await?;
        a.click().await?;
        a.send_keys(MESSAGE).await?;
        a.send_keys(Key::Enter).await?;
        return Ok(true);
    }
}

#[tokio::main]
async fn main() -> WebDriverResult<()> {
    let send_at = std::env::var("SEND_AT").unwrap_or_else(|_| SEND_AT.to_string());
    let time = chrono::NaiveTime::parse_from_str(&send_at, "%H:%M").unwrap();

    let raw = fs::read_to_string(COOKIES_PATH).unwrap();
    let cookies: Vec<serde_json::Value> = serde_json::from_str(&raw).unwrap();
    let list = fs::read_to_string(LIST_PATH).unwrap();

    let mut caps = DesiredCapabilities::chrome();
    if HEADLESS {
        caps.set_headless()?;
    }
    caps.set_no_sandbox()?;
    caps.set_disable_dev_shm_usage()?;
    caps.set_disable_gpu()?;
    caps.add_arg("--window-size=1920,1080")?;

    let mut driver = WebDriver::new(DRIVER_URL, caps.clone()).await?;
    apply_cookies(&driver, &cookies).await?;

    loop {
        let now = chrono::Local::now();
        let mut target = now
            .date_naive()
            .and_time(time)
            .and_local_timezone(chrono::Local)
            .unwrap();
        if target <= now {
            target += chrono::Duration::days(1);
        }
        println!("next run at {}", target);
        tokio::time::sleep((target - now).to_std().unwrap()).await;

        for username in list.lines() {
            let username = username.trim();
            if username.is_empty() {
                continue;
            }

            match send_streak(&mut driver, &caps, &cookies, username).await {
                Ok(true) => println!("sent to {}", username),
                _ => println!("skipped {}", username),
            }
        }
    }
}
