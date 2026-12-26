use std::fs;
use std::time::Duration;
use thirtyfour::common::cookie::Cookie;
use thirtyfour::prelude::*;

#[tokio::main]
async fn main() -> WebDriverResult<()> {
    let mut driver = WebDriver::new("http://localhost:9515", DesiredCapabilities::chrome()).await?;

    let raw = fs::read_to_string("/home/whites/Downloads/tiktok/src/cookies.json").unwrap();
    let cookies: Vec<serde_json::Value> = serde_json::from_str(&raw).unwrap();

    let list = fs::read_to_string("/home/whites/Downloads/tiktok/src/list.txt").unwrap();

    for username in list.lines() {
        let username = username.trim();
        if username.is_empty() {
            continue;
        }

        loop {
            driver
                .goto(format!("https://www.tiktok.com/@{}", username))
                .await?;

            for c in &cookies {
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

            driver.refresh().await?;
            tokio::time::sleep(Duration::from_secs(3)).await;

            // captcha found -> restart browser and retry this username
            // captcha found -> restart browser and retry this username
            let captcha = driver
                .query(By::Css("div[class*='captcha'], div[id*='captcha']"))
                .nowait()
                .exists()
                .await?;
            if captcha {
                let _ = driver.clone().quit().await;
                driver =
                    WebDriver::new("http://localhost:9515", DesiredCapabilities::chrome()).await?;
                tokio::time::sleep(Duration::from_secs(5)).await;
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
            a.send_keys("Streak").await?;
            a.send_keys(Key::Enter).await?;

            tokio::time::sleep(Duration::from_secs(30)).await; // note: this now runs per username
            break;
        }
    }

    driver.quit().await?;
    Ok(())
}
