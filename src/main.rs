use std::io::{Write, stdout};
use std::process::ExitCode;

use traderspost::{Client, ClientBuilder};

#[tokio::main]
async fn main() -> ExitCode {
    match start().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("TradersPost: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn start() -> Result<(), Box<dyn std::error::Error>> {
    // Reads TRADERSPOST_TOKEN, and TRADERSPOST_BASE_URL and TRADERSPOST_GATEWAY_URL for another server than the real one.
    let client = ClientBuilder::from_env().build()?;
    run(&client, &mut stdout()).await
}

async fn run(client: &Client, out: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
    let account = client.account().get().await?;
    writeln!(out, "Connected to TradersPost as {}.", account.name)?;

    // Your app starts here.

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCOUNT: &str = r#"{"id": "00000000-0000-4000-b000-000000000001", "name": "Test account", "status": "paid", "timezone": "America/New_York", "is_active": true}"#;

    #[tokio::test]
    async fn it_connects() {
        // Answers as TradersPost does. Add the calls that your app makes.
        let mut api = mockito::Server::new_async().await;
        api.mock("GET", "/v1/account")
            .with_header("Content-Type", "application/json")
            .with_body(ACCOUNT)
            .create_async()
            .await;
        let client = Client::builder()
            .token("test-token")
            .base_url(api.url())
            .build()
            .unwrap();

        let mut out = Vec::new();
        run(&client, &mut out).await.unwrap();

        assert_eq!(
            String::from_utf8(out).unwrap(),
            "Connected to TradersPost as Test account.\n"
        );
    }
}
