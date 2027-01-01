# TechTree

> **Front-end demo only. There is no backend.**
> No server, database, login, payments or real barcode scanning. Points, trees and discounts are sample numbers held in memory, and they reset when you refresh the page. Nothing you type is saved or sent, but please don't enter a real password.

**Try it live:** https://lrnzofd.github.io/TechTree/

<p align="center">
  <img src="docs/demo.gif" width="270" alt="Animated walkthrough: the tree grows on the opening screen, six batteries are dropped off for 30 points, two trees are planted, and a discount is redeemed" />
</p>

## Description

TechTree is a mobile and web platform that turns recycling batteries and small electronics into an incentive system.

Metro Manila has only two formal e-waste facilities, so recycling a few dead batteries usually means a special trip. TechTree moves the drop-off to places people already visit, such as 7-Eleven branches, and gives them a reason to do it: points that help plant trees and come back as a store discount. The goal is to make small e-waste recycling as easy as a routine errand.

| Partner in the concept | Role |
|---|---|
| 7-Eleven | Drop-off points, barcode scanning and discount rewards |
| FEED (Fostering Education & Environment for Development) | Tree planting |
| Envirocycle | Certified processing of the collected e-waste |

This repo recreates the mobile app's Figma design as a clickable app, written in Rust with [Leptos](https://leptos.dev) and compiled to WebAssembly. It runs in any modern browser, on a phone or a computer. The layout and palette follow the Figma file, with added depth: raised buttons and cards, a hillside behind the tree, a paper ticket for the barcode, and darker label text that is easier to read.

![Sign in, main menu, earn points and history screens](docs/screens.jpg)

## Main functionality

- **Dispose e-waste.** Choose the type of battery and the quantity, enter your location, and see nearby drop-off branches.
- **Earn points by barcode.** Show the barcode to the cashier. Once it is scanned, points are added to your balance.
- **Plant a tree.** Spend points on a tree-planting contribution. The app stops you if you don't have enough.
- **Redeem a discount.** Each planted tree earns a discount. Choose how much to use and get a barcode for the store.
- **Track your impact.** The main menu shows trees planted, available points and discount earned.
- **Transaction history.** Every drop-off, planting and redemption is listed with its date, newest first.

In this demo the scan, the planting and the accounts are [simulated](#what-is-simulated).

## Animations

The main idea is that **the tree grows from its roots**: on the opening screen, and again each time you plant one. The rest is small and shows what just happened.

- Balances count up or down to their new value.
- A scanner line sweeps the barcode.
- The battery charges up, and the battery types drop open.
- Screens dissolve, move in or push back, as set in the Figma prototype.
- Buttons press in, and error messages nudge.

Nothing loops forever, and all of it switches off for anyone who has asked their device for less motion.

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

`cargo test` checks the points rules. `trunk build --release` makes a static site in `dist/`. `sh scripts/deploy.sh` tests, builds and publishes the live site to the `gh-pages` branch.

## Try it

1. Press **LOGIN** (the fields can stay empty), then **PRESS ME**.
2. **Dispose e-waste:** choose a battery type, enter `6`, and confirm through to the barcode. **DONE** stands in for the cashier's scan and adds 30 points.
3. **Plant a tree:** enter `2`. It costs 20 points and earns a 3 PHP discount.
4. **Redeem discount:** enter `1.50`, then check **History**.
5. **Reset demo**, at the top right of the main menu, brings back the starting balances and sample history.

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
| `style.css` | Layout and colors from Figma, plus the depth and animations |
| `assets/` | Images and icons from Figma |

7-Eleven, FEED and Envirocycle are named to explain the concept. This demo is not connected to them. Map images are from Google Maps.
