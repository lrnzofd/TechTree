# TechTree

> **Front-end demo only. There is no backend.**
> No server, database, login, payments or real barcode scanning. Points, trees and discounts are sample numbers held in memory, and they reset when you refresh the page. Nothing you type is saved or sent, but please don't enter a real password.

![Sign in, main menu, earn points and history screens](docs/screens.jpg)

## About

TechTree turns recycling batteries and small electronics into an incentive system. Metro Manila has only two formal e-waste facilities, so the idea is to make recycling as easy as a routine errand instead of a special trip.

1. **Sign up** and get a scannable barcode.
2. **Drop off** e-waste at a partner point, such as a 7-Eleven branch in Metro Manila. Staff scan the barcode to log it, and you earn points.
3. **Plant a tree.** Points become a tree-planting contribution through FEED (Fostering Education & Environment for Development).
4. **Get a discount.** Once the planting is verified, you get a discount to redeem at 7-Eleven.

In the concept, Envirocycle handles the certified processing of the collected e-waste.

This repo recreates the mobile app's Figma design as a clickable app, written in Rust with [Leptos](https://leptos.dev) and compiled to WebAssembly. It runs in any modern browser, on a phone or a computer.

## Run it

You need [Rust](https://rustup.rs) and [Trunk](https://trunkrs.dev).

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install --locked trunk
```

```bash
trunk serve --open
```

`cargo test` checks the points rules. `trunk build --release` makes a static site in `dist/`.

## Try it

1. Press **LOGIN** (the fields can stay empty), then **PRESS ME**.
2. **Dispose e-waste:** choose a battery type, enter `6`, and confirm through to the barcode. **DONE** stands in for the cashier's scan and adds 30 points.
3. **Plant a tree:** enter `2`. It costs 20 points and earns a 3 PHP discount.
4. **Redeem discount:** enter `1.50`, then check **History**.

## What is simulated

| In the app | In this demo |
|---|---|
| Sign in, sign up and social login | Any input continues, no account is made |
| Barcode, branch and reference number | The same sample every time |
| Maps | Still images from the design |
| Staff scan | The **DONE** button |
| Tree-planting verification | Instant |
| Older history rows | Sample data from the design, not part of your balance |
| Settings, Profile and notifications | Not in the design yet, so they show a short message |

**Demo rates:** 1 item = 5 points, 1 tree = 10 points, and each tree earns 1.50 PHP. The tree and discount rates come from the sample history in the design. The points per item are a placeholder.

## Code

| File | What it does |
|---|---|
| `src/screens.rs` | Every screen and how they connect |
| `src/wallet.rs` | Points, trees and discount rules, with tests |
| `style.css` | Sizes and colors from Figma |
| `assets/` | Images and icons from Figma |

7-Eleven, FEED and Envirocycle are named to explain the concept. This demo is not connected to them. Map images are from Google Maps.
