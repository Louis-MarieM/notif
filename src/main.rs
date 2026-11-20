mod scraper;

use tokio;

#[tokio::main]
async fn main() {
    let scraper_handle: tokio::task::JoinHandle<()> = tokio::task::spawn_blocking(|| {
        scraper::run_scraper();
    });
}

