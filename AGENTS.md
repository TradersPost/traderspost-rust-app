# Rules for working on this app

For AI coding agents and for people. It is a Rust program on [TradersPost](https://docs.traderspost.io), made with the
[TradersPost Rust SDK](https://github.com/TradersPost/traderspost-rust-sdk#readme). Read the README of the SDK before you call something new: never guess a name.

## Commands

| Command | What it does |
| ------- | ------------ |
| `cargo run --quiet` | Runs the program. It needs `TRADERSPOST_TOKEN` |
| `cargo test` | The tests. They need no account and no network |
| `cargo clippy --all-targets -- -D warnings && cargo test` | Everything that has to pass before a change is done |
| `cargo fmt` | Formats the code |
| `cargo add <crate>` | Adds a package |

To try it, start the pretend TradersPost server with `npx https://github.com/TradersPost/traderspost-app-kit/releases/latest/download/mock.tgz`
and set `TRADERSPOST_BASE_URL=http://127.0.0.1:8898` and `TRADERSPOST_TOKEN=mock-token`. **Use this while you work.** A call it does not know answers 501.

## Where things are

| File | What is in it |
| ---- | ------------- |
| `src/main.rs` | **`run`: the app starts here.** `main` makes the client, and the test is at the end |

`traderspost.json` has the commands for tools.

## Never break these

1. **Never use a real account to try something,** and never ask for or print a token. Without `TRADERSPOST_BASE_URL` the calls go to the real TradersPost.
2. **Never send an order again by yourself.** The SDK does not repeat a call. When an order got no answer, the broker may have it: look at the orders first.
3. **Trade in paper accounts unless the person says otherwise.** Real money needs a token that allows it and a clear yes from them.
4. **Only the accounts of the person whose token it is.** Never trade for somebody else, and never copy trades between people. TradersPost does not allow it.
5. **No secret in the code, in a log or in git.** The token comes from the environment.
6. **No polling.** The live stream of the SDK tells of changes of orders, positions and prices.
7. **A number that is not known is not zero.** Never add up real money and paper, or two currencies.

A change of what the app does comes with a test. For anything that sends an order, test that nothing is sent when it should not be.

## About this app

Nothing yet. Say here what it does, for whom, and what was decided, so that the next agent knows it too.
