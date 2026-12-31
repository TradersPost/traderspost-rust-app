# traderspost-rust-app

**An empty Rust program on [TradersPost](https://traderspost.io), for you and your AI coding agent to build on.** It connects and says so. The rest is yours:
a bot, an alert or a report. The server behind an app starts from [traderspost-rust-server](https://github.com/TradersPost/traderspost-rust-server).

It uses the [TradersPost Rust SDK](https://github.com/TradersPost/traderspost-rust-sdk).

## Start

You need [Rust](https://rustup.rs) 1.89 or newer. With the [TradersPost command line](https://github.com/TradersPost/traderspost-cli):

```bash
tp new my-app --program rust
```

Without it, choose **Use this template** on GitHub. Then, in the folder of the app:

```bash
cargo fetch
cargo test
```

## Run it

Without an account, use a pretend TradersPost server with invented accounts and prices. It needs [Node](https://nodejs.org) and a terminal of its own:

```bash
npx https://github.com/TradersPost/traderspost-app-kit/releases/latest/download/mock.tgz
```

Then run the program against it:

```bash
export TRADERSPOST_BASE_URL=http://127.0.0.1:8898 TRADERSPOST_TOKEN=mock-token
cargo run --quiet
```

It says `Connected to TradersPost as Mock account.`

With your own account, make an API token in the settings of TradersPost, set it as `TRADERSPOST_TOKEN`, and unset `TRADERSPOST_BASE_URL`. A token is like a
password: keep it out of the code and out of git. Leave out the permission for live trading until you want real money to move.

**The public API is not open to everyone yet.** Until it is, use the pretend server. The [documentation](https://docs.traderspost.io) has the news.

## Build your app

Open the folder in your AI coding agent and tell it what the program should do:

```text
Read AGENTS.md first. I want a program that writes my open positions to a file at the end of each day.

Ask me what you need to know, and show me a short plan before you change anything.
Try it with invented accounts, never with a real one.
```

Your app starts in [`src/main.rs`](src/main.rs).

## License

[Apache 2.0](LICENSE)
