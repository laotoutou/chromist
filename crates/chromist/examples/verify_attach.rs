use chromist::Browser;
use std::{env, process::ExitCode};

#[tokio::main]
async fn main() -> ExitCode {
    let mode = env::args().nth(1).expect("expected mode");
    let endpoint = env::var("CHROMIST_TEST_ENDPOINT").expect("endpoint missing");
    let result = if mode == "http" {
        Browser::connect_to_http(endpoint).await
    } else {
        Browser::connect(endpoint).await
    };
    let browser = match result {
        Ok(browser) => browser,
        Err(_) => {
            println!("attach_failed");
            return ExitCode::from(2);
        }
    };
    match browser.version().await {
        Ok(version) => println!("{}", version.product),
        Err(_) => return ExitCode::from(3),
    }
    drop(browser);
    ExitCode::SUCCESS
}
