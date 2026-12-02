use reqwest::{Error, StatusCode};
use reqwest::blocking::{Client, Response};
use scraper::{Html, Selector};
use secrecy::{ExposeSecret, SecretBox, SecretString};
use serde_json::json;
use std::thread;
use std::time::Duration;

pub fn run_scraper() -> () {
    // 00 - Configuration
    dotenvy::dotenv().ok();
    let discord_webhool_url: SecretBox<str> = SecretString::from(std::env::var("DISCORD_WEBHOOK_URL").expect("DISCORD_WEBHOOK_URL variable missing"));
    let discord_user_id: SecretBox<str> = SecretString::from(std::env::var("DISCORD_USER_ID").expect("DISCORD_USER_ID variable missing"));
    let url: &str = "https://http.cat/status/200";
    let css_selection_compared: &str = "section";

    // 01 - Setup
    let mut previous_html_selection: Option<String>;
    let mut current_html_selection: Option<String>;
    let http_client: Client = Client::new();

    // 02 - First call
    let mut html_content: String = String::new();
    if let Ok((status, http_body_response)) = get_http_result(&http_client, url) {
        if status.is_success() {
            html_content = http_body_response;
        }
    }
    previous_html_selection = extract_visible_text(&html_content, css_selection_compared);

    // 03 - Main loop
    let mut count: i16 = 1;
    loop {
        // 03.1 - Mock changes on page
        let alt_url: &str = "https://http.cat/status/214";
        let alt_page: bool = rand::random_bool(0.25);
        let url_called: &str = if alt_page {alt_url} else {url};

        // 03.2 - Get current page
        // TODO : Retry si le code n'est pas 200, max 3 fois.
        let mut new_html_content: String = String::new();
        if let Ok((status, http_body_response)) = get_http_result(&http_client, url_called) {
            if status.is_success() {
                new_html_content = http_body_response;
            }
        }
        current_html_selection = extract_visible_text(&new_html_content, css_selection_compared);

        //03.3 - Comparison
        if previous_html_selection != current_html_selection {
            println!("Page changes from : {:#?}", previous_html_selection);
            println!("To : {:#?}", current_html_selection);
            let result_notif: Result<(), Error> = send_discord_notification(&http_client, discord_webhool_url.expose_secret(), " Test from Notif");
            println!("Envoie de le notif : {:#?}", result_notif);
            break;
        } else {
            previous_html_selection = current_html_selection;
        }

        //03.4 - Delay before next call
        let duration_in_ms: u64 = rand::random_range(5238..=23597);
        let sleep_duration: Duration = Duration::from_millis(duration_in_ms);
        println!("Waiting {}ms for the {}th time", sleep_duration.as_millis(), count);
        thread::sleep(sleep_duration);

        // 03.5 - Max try
        count += 1;
        if count > 8 {
            break;
        }
    }
    println!("---- That's all Folks! ----")
}

fn get_http_result(client: &Client, url: &str) -> Result<(StatusCode, String), Error>{
    let http_result: Response = client.get(url).send()?;

    let status: StatusCode = http_result.status();
    let http_body_response: String = http_result.text()?;

    return Ok((status, http_body_response));
}

fn extract_visible_text(html: &str, css_selection: &str) -> Option<String> {
    let document: Html = Html::parse_document(html);
    let selector = Selector::parse(css_selection).ok()?;

    let element = document.select(&selector).next()?;

    let text = element
        .text()
        .collect::<Vec<_>>()
        .join(" ");

    Some(text)
}

fn send_discord_notification(client: &Client, webhook_url: &str, message: &str) -> Result<(), Error> {
    client.post(webhook_url).json(&json!({"content": message})).send()?.error_for_status()?;
    Ok(())
}